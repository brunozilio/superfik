//! Where a run may look without asking: its project (the repository
//! holding the working directory, or the working directory itself) and
//! the files the user referenced. A read anywhere else (`~/.ssh`, another
//! project) is asked for like an edit, so an agent talked into it by what
//! it read cannot quietly take a secret off the computer.

use std::path::{Component, Path, PathBuf};

use super::Workspace;

/// `path` with `.` and `..` folded away and, as far as it exists on
/// disk, its links followed, so neither can step out of the project.
fn settled(path: &Path) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    // The longest part that exists, followed; the rest kept as written.
    let mut existing = out.as_path();
    let mut rest = Vec::new();
    while let Some(parent) = existing.parent() {
        if let Ok(real) = existing.canonicalize() {
            return rest.into_iter().rev().fold(real, |acc: PathBuf, name| acc.join(name));
        }
        rest.extend(existing.file_name());
        existing = parent;
    }
    out
}

impl Workspace {
    /// The project's root: the repository around the working directory,
    /// or the working directory when it is in none.
    fn project_root(&self) -> PathBuf {
        let cwd = settled(&self.cwd);
        cwd.ancestors().find(|dir| dir.join(".git").exists()).map_or_else(|| cwd.clone(), Path::to_path_buf)
    }

    /// Whether reading `path` stays inside the project or a referenced
    /// file (or folder).
    pub fn may_read(&self, path: &Path) -> bool {
        let path = settled(&if path.is_absolute() { path.to_path_buf() } else { self.cwd.join(path) });
        path.starts_with(self.project_root())
            || self.referenced.iter().any(|granted| path.starts_with(settled(granted)))
    }

    /// The first of `paths` (as the model gave them) a read may not reach
    /// without asking.
    pub fn outside<'a>(&self, paths: impl IntoIterator<Item = &'a str>) -> Option<PathBuf> {
        paths.into_iter().map(|path| self.resolve(path)).find(|path| !self.may_read(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_project_and_referenced_files_are_inside_and_the_rest_is_not() {
        let home = tempfile::tempdir().expect("dir");
        let project = home.path().join("rocket");
        std::fs::create_dir_all(project.join(".git")).expect("repo");
        std::fs::create_dir_all(project.join("src")).expect("src");
        std::fs::create_dir_all(home.path().join(".ssh")).expect("ssh");
        std::fs::write(home.path().join("notes.md"), "n").expect("notes");
        let mut workspace = Workspace::new(project.join("src"));
        assert!(workspace.may_read(Path::new("main.rs")), "relative, not there yet");
        assert!(workspace.may_read(&project.join("Cargo.toml")), "the repository's root");
        assert!(!workspace.may_read(&home.path().join(".ssh/id_ed25519")));
        assert!(!workspace.may_read(Path::new("../../.ssh/id_ed25519")), "no climbing out");
        assert!(!workspace.may_read(&home.path().join("notes.md")));
        workspace.referenced = vec![home.path().join("notes.md")];
        assert!(workspace.may_read(&home.path().join("notes.md")), "the user pointed at it");
        assert_eq!(workspace.outside(["main.rs", "/etc/hosts"]), Some(PathBuf::from("/etc/hosts")));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_project_is_outside() {
        let home = tempfile::tempdir().expect("dir");
        let project = home.path().join("rocket");
        std::fs::create_dir_all(&project).expect("project");
        std::fs::create_dir_all(home.path().join(".ssh")).expect("ssh");
        std::os::unix::fs::symlink(home.path().join(".ssh"), project.join("keys")).expect("link");
        let workspace = Workspace::new(&project);
        assert!(!workspace.may_read(Path::new("keys/id_ed25519")));
    }
}
