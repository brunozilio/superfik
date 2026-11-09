//! A process started with everything it starts, so a time limit ends the
//! whole tree and not only the shell at its root (ADR 0013).
//!
//! - Unix: the child leads its own process group; [`Tree::kill`] signals
//!   the group.
//! - Windows: the child is assigned to a Job Object; [`Tree::kill`]
//!   terminates the job. The job closes with the `Tree`, and with it any
//!   descendant still running (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), so
//!   nothing a command left behind outlives it, even if the app crashes.

#![allow(unsafe_code)]

use std::io;
use std::process::{Child, Command};

/// A spawned child and its descendants.
#[derive(Debug)]
pub struct Tree {
    child: Child,
    #[cfg(windows)]
    job: job::Job,
}

impl Tree {
    /// Spawns `command` as the root of a tree.
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(command, 0);
        let child = command.spawn()?;
        #[cfg(windows)]
        {
            let job = job::Job::new()?;
            if let Err(error) = job.assign(&child) {
                let mut child = child;
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            Ok(Self { child, job })
        }
        #[cfg(not(windows))]
        Ok(Self { child })
    }

    /// The process at the root, to take its pipes and wait for it.
    pub fn child(&mut self) -> &mut Child {
        &mut self.child
    }

    /// Ends the root and every process it started. Best effort: a tree
    /// already gone is not an error.
    pub fn kill(&mut self) {
        #[cfg(unix)]
        if let Ok(group) = i32::try_from(self.child.id()) {
            // SAFETY: `kill` takes plain integers; a negative pid names the
            // process group the child leads (`process_group(0)`).
            unsafe { libc::kill(-group, libc::SIGKILL) };
        }
        #[cfg(windows)]
        self.job.terminate();
        let _ = self.child.kill();
    }
}

#[cfg(windows)]
mod job {
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
        TerminateJobObject,
    };

    /// An owned Job Object handle that kills its processes when closed.
    #[derive(Debug)]
    pub(super) struct Job(HANDLE);

    // SAFETY: a Job Object handle is a process-wide kernel handle, valid on
    // any thread; `Job` owns it and every call on it is thread-safe in
    // Windows, so moving or sharing it across threads is sound.
    unsafe impl Send for Job {}
    // SAFETY: as above; `&Job` only assigns or terminates through the handle.
    unsafe impl Sync for Job {}

    impl Job {
        pub(super) fn new() -> io::Result<Self> {
            // SAFETY: null attributes and name create an unnamed job owned
            // by this process; the handle is checked before use.
            let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = Self(handle);
            // SAFETY: a zeroed limit structure is valid; only the flag is set.
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: the pointer and size describe `limits`, alive for the call.
            let set = unsafe {
                SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    u32::try_from(std::mem::size_of_val(&limits)).unwrap_or(u32::MAX),
                )
            };
            if set == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(job)
        }

        pub(super) fn assign(&self, child: &Child) -> io::Result<()> {
            // SAFETY: both handles are open: the job is owned, the child alive.
            if unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }

        pub(super) fn terminate(&self) {
            // SAFETY: the job handle is owned and open.
            unsafe { TerminateJobObject(self.0, 1) };
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle is owned and closed once.
            unsafe { CloseHandle(self.0) };
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    fn alive(pid: i32) -> bool {
        // SAFETY: signal 0 only checks that the process exists.
        unsafe { libc::kill(pid, 0) == 0 }
    }

    #[test]
    fn killing_the_tree_ends_what_the_root_started() -> io::Result<()> {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "sleep 30 & echo $!; wait"]).stdout(Stdio::piped());
        let mut tree = Tree::spawn(&mut command)?;
        let stdout = tree.child().stdout.take().ok_or_else(|| io::Error::other("no stdout"))?;
        let mut line = String::new();
        io::BufReader::new(stdout).read_line(&mut line)?;
        let grandchild: i32 = line.trim().parse().map_err(io::Error::other)?;
        assert!(alive(grandchild));

        tree.kill();
        tree.child().wait()?;
        let deadline = Instant::now() + Duration::from_secs(5);
        while alive(grandchild) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!alive(grandchild), "the grandchild outlived the tree");
        Ok(())
    }
}
