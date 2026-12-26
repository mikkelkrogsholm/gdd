//! Git queries used by Guard policy and installation.
use super::invalid;
use crate::bundle::repository::Repository::Active;
pub(super) use crate::bundle::repository::{Candidate, Snapshot};
use std::{io, path::PathBuf};

pub fn line(args: &[&str]) -> io::Result<String> {
    Active.line(args)
}

pub fn resolve(revision: &str) -> io::Result<String> {
    Active.commit(revision)
}

pub fn root() -> io::Result<PathBuf> {
    if !line(&["rev-parse", "--show-prefix"])?.is_empty() {
        return Err(invalid("Run GDD Guard from the Git worktree root."));
    }
    Ok(PathBuf::from(line(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?)
    .join("gdd-guard"))
}

pub fn branch() -> io::Result<String> {
    line(&["rev-parse", "--abbrev-ref", "HEAD"])
}

pub fn changed(base: &str, tree: &str) -> io::Result<Vec<String>> {
    Ok(Active
        .read(&[
            "diff-tree",
            "--no-commit-id",
            "-r",
            "--no-renames",
            "--name-only",
            "-z",
            base,
            tree,
        ])?
        .split_terminator('\0')
        .map(str::to_owned)
        .collect())
}

pub fn ancestor(base: &str, commit: &str) -> io::Result<bool> {
    match Active
        .command(&["merge-base", "--is-ancestor", base, commit])
        .status()?
        .code()
    {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(io::Error::other(
            "Could not compare the candidate and target commits.",
        )),
    }
}
