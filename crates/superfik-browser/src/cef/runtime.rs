//! Starting CEF: from the framework inside this app's bundle on macOS,
//! from the files beside the executable on Linux.

use std::path::{Path, PathBuf};

use welding::{CefRuntime, CefRuntimeConfig, CefSandboxMode};

/// Where CEF's files are: `Contents/Frameworks` of the bundle on macOS.
#[cfg(target_os = "macos")]
fn cef_files(exe: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(exe
        .parent()
        .and_then(Path::parent)
        .map(|contents| contents.join("Frameworks"))
        .ok_or("the app is not inside a bundle")?)
}

/// Where CEF's files are: `libcef.so`, its resources and locales sit
/// beside the executable on Linux (copied there by the build, and by
/// `scripts/bundle-linux.sh` into the package).
#[cfg(target_os = "linux")]
fn cef_files(exe: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = exe.parent().ok_or("the executable has no folder")?;
    if !dir.join("icudtl.dat").exists() {
        return Err(format!("CEF's files are not beside {}", exe.display()).into());
    }
    Ok(dir.to_path_buf())
}

/// Starts CEF from the files this platform keeps it in.
pub(super) fn runtime(
    root: &Path,
    certificate_spki: Option<&str>,
    reduced_services: bool,
    proxy: Option<std::net::SocketAddr>,
) -> Result<CefRuntime, Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    let frameworks = cef_files(&exe)?;
    std::fs::create_dir_all(root)?;
    let mut config = CefRuntimeConfig::new(frameworks, CefSandboxMode::UnsandboxedTrustedContent);
    config.cache_path = Some(root.to_path_buf());
    // Chromium's Safe Storage would otherwise ask for the login keychain
    // password at launch, blocking CEF until someone answers.
    config.command_line_switches = crate::services::switches();
    if cfg!(debug_assertions) && !reduced_services {
        config.command_line_switches.retain(|(name, _)| crate::services::ESSENTIAL.contains(&name.as_str()));
    }
    if cfg!(debug_assertions)
        && let Some(spki) = certificate_spki
    {
        config.command_line_switches.push(("ignore-certificate-errors-spki-list".into(), Some(spki.into())));
    }
    if let Some(proxy) = proxy {
        config.command_line_switches.extend(crate::services::through(proxy));
    }
    Ok(CefRuntime::initialize(config)?)
}
