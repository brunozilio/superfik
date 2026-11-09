//! Runs the command an agent asked to run with secrets in its environment.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What a command left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    /// Exit code; `None` when it was killed (a signal, or the time limit).
    pub code: Option<i32>,
    /// Standard output, then standard error.
    pub output: String,
    pub timed_out: bool,
}

pub trait CommandRunner: Send + Sync {
    fn run(&self, command: &str, cwd: &Path, env: &[(String, String)], limit: Duration) -> Result<Ran, String>;
}

/// The user's login shell (`$SHELL -lc`), so the command finds the tools
/// it would find in a terminal; `/bin/sh` without one.
#[derive(Debug, Default, Clone, Copy)]
pub struct ShellRunner;

/// How often a running command is checked against its time limit.
const POLL: Duration = Duration::from_millis(25);

impl CommandRunner for ShellRunner {
    fn run(&self, command: &str, cwd: &Path, env: &[(String, String)], limit: Duration) -> Result<Ran, String> {
        let mut tree = superfik_process::Tree::spawn(
            shell(command)
                .current_dir(cwd)
                .envs(env.iter().map(|(k, v)| (k, v)))
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
        )
        .map_err(|error| error.to_string())?;
        // Both pipes drain on their own threads so a chatty command never
        // blocks on a full pipe.
        let drain = |pipe: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut bytes = Vec::new();
                if let Some(mut pipe) = pipe {
                    let _ = pipe.read_to_end(&mut bytes);
                }
                bytes
            })
        };
        let stdout = drain(tree.child().stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let stderr = drain(tree.child().stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
        let started = Instant::now();
        let (status, timed_out) = loop {
            if let Some(status) = tree.child().try_wait().map_err(|error| error.to_string())? {
                break (Some(status), false);
            }
            if started.elapsed() >= limit {
                // The whole tree: a login shell's children would
                // otherwise keep the secrets and the pipes alive.
                tree.kill();
                break (tree.child().wait().ok(), true);
            }
            std::thread::sleep(POLL);
        };
        let mut output = stdout.join().unwrap_or_default();
        output.extend(stderr.join().unwrap_or_default());
        Ok(Ran {
            code: status.and_then(|s| s.code()).filter(|_| !timed_out),
            output: String::from_utf8_lossy(&output).into_owned(),
            timed_out,
        })
    }
}

#[cfg(unix)]
fn shell(command: &str) -> Command {
    let shell = std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/bin/sh".into());
    let mut cmd = Command::new(shell);
    cmd.args(["-lc", command]);
    cmd
}

#[cfg(windows)]
fn shell(command: &str) -> Command {
    let git_bash = git_bash_candidates(|name| std::env::var_os(name)).into_iter().find(|path| path.is_file());
    let (program, args) = windows_shell(command, git_bash.as_deref());
    let mut cmd = superfik_process::command(program);
    cmd.args(args);
    cmd
}

/// Where Git for Windows keeps its `bash.exe`. Never `System32\bash.exe`,
/// which is WSL's and runs in another system. Pure.
#[cfg_attr(not(windows), allow(dead_code))]
fn git_bash_candidates(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Vec<std::path::PathBuf> {
    [("ProgramFiles", &["Git", "bin"][..]), ("LOCALAPPDATA", &["Programs", "Git", "bin"][..])]
        .into_iter()
        .filter_map(|(name, parts)| {
            let base = std::path::PathBuf::from(var(name).filter(|value| !value.is_empty())?);
            Some(parts.iter().fold(base, |path, part| path.join(part)).join("bash.exe"))
        })
        .collect()
}

/// How Windows runs `command` (ADR 0013): agents write POSIX shell, so Git
/// for Windows' `bash` (a login shell, like `$SHELL -lc`) when it is
/// installed; else PowerShell, handed the command encoded (UTF-16LE,
/// base64) so no quoting rule of the command line can change it. Pure.
#[cfg_attr(not(windows), allow(dead_code))]
fn windows_shell(command: &str, git_bash: Option<&Path>) -> (std::ffi::OsString, Vec<String>) {
    use base64::Engine;
    match git_bash {
        Some(bash) => (bash.as_os_str().to_owned(), vec!["-lc".into(), command.to_owned()]),
        None => {
            let utf16: Vec<u8> = command.encode_utf16().flat_map(u16::to_le_bytes).collect();
            let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
            let args = ["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand"];
            ("powershell.exe".into(), args.into_iter().map(str::to_owned).chain([encoded]).collect())
        }
    }
}

#[cfg(test)]
mod windows_shell_tests {
    use super::*;

    #[test]
    fn git_bash_runs_the_command_as_written() {
        let bash = std::path::PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
        let (program, args) = windows_shell(r#"export A="b c" && echo "$A""#, Some(&bash));
        assert_eq!(program, bash.as_os_str());
        assert_eq!(args, ["-lc", r#"export A="b c" && echo "$A""#]);
    }

    #[test]
    fn powershell_receives_the_command_encoded() {
        let (program, args) = windows_shell("echo \"a&b\"", None);
        assert_eq!(program, "powershell.exe");
        assert_eq!(args[..4], ["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand"]);
        // "echo \"a&b\"" in UTF-16LE, base64.
        assert_eq!(args[4], "ZQBjAGgAbwAgACIAYQAmAGIAIgA=");
    }

    #[test]
    fn git_bash_is_looked_for_where_git_installs_it() {
        let var = |name: &str| match name {
            "ProgramFiles" => Some(r"C:\Program Files".into()),
            "LOCALAPPDATA" => Some(r"C:\Users\ana\AppData\Local".into()),
            _ => None,
        };
        let candidates = git_bash_candidates(var);
        let expected = std::path::PathBuf::from(r"C:\Program Files").join("Git").join("bin").join("bash.exe");
        assert_eq!(candidates[0], expected);
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|path| !path.to_string_lossy().contains("System32")));
    }
}

#[cfg(all(test, unix))]
mod time_limit_tests {
    use super::*;

    #[test]
    fn the_time_limit_ends_what_the_command_started() -> Result<(), String> {
        let started = Instant::now();
        // The background `sleep` holds the output pipe: killing only the
        // shell would leave the run waiting for it.
        let ran = ShellRunner.run("sleep 30 & sleep 30", Path::new("/"), &[], Duration::from_millis(200))?;
        assert!(ran.timed_out);
        assert!(started.elapsed() < Duration::from_secs(10), "took {:?}", started.elapsed());
        Ok(())
    }
}
