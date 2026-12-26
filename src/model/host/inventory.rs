//! Trusted host selection for verification independent of worker access.

use super::{CodeSnapshot, invalid, snapshot_code};
use crate::{bundle::portable_path, canonical_digest, input, validation::to_json};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Exact files and complete directory trees relative to a host-selected root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationInventory {
    pub format: String,
    pub files: Vec<String>,
    pub trees: Vec<String>,
}

impl TryFrom<&input::Value> for VerificationInventory {
    type Error = io::Error;

    fn try_from(value: &input::Value) -> io::Result<Self> {
        // Serde also accepts positional arrays for structs. The policy must be an object.
        if !matches!(value, input::Value::Object(_)) {
            return Err(invalid("Supply a verification inventory object."));
        }
        Ok(serde_json::from_value(to_json(value)?)?)
    }
}

impl VerificationInventory {
    /// Bind the reviewed selection independently of the files it currently expands to.
    pub fn identity(&self) -> String {
        // Old content-only receipts cannot establish the original permissions.
        canonical_digest(&serde_json::json!({
            "policy":self, "snapshot":super::SNAPSHOT_WITH_MODES, "unix_execute_bits":cfg!(unix)
        }))
    }

    /// Discover every selected regular file and hash it with the ordinary snapshot format.
    pub fn snapshot(&self, root: &Path) -> io::Result<CodeSnapshot> {
        if self.format != "gdd-inventory/0.1" {
            return Err(invalid("Unsupported verification inventory format."));
        }
        let mut selections = BTreeSet::new();
        for name in self.files.iter().chain(&self.trees) {
            check_name(name)?;
            if !selections.insert(name.as_str()) {
                return Err(invalid("A verification inventory cannot repeat a path."));
            }
        }
        for name in &selections {
            if name
                .match_indices('/')
                .any(|(i, _)| selections.contains(&name[..i]))
            {
                return Err(invalid("Verification inventory paths cannot overlap."));
            }
        }
        // A trailing separator can make symlink_metadata follow a linked root.
        let root: PathBuf = root.components().collect();
        let names = self.expand(&root)?;
        if names.is_empty() {
            return Err(invalid("Select at least one regular verification input."));
        }
        let files = names.iter().map(String::as_str).collect::<Vec<_>>();
        let snapshot = snapshot_code(&root, &files)?;
        if !self.trees.is_empty() && self.expand(&root)? != names {
            return Err(invalid(
                "Verification inventory membership changed during capture.",
            ));
        }
        Ok(snapshot)
    }

    fn expand(&self, root: &Path) -> io::Result<BTreeSet<String>> {
        check_directory(root)?;
        let mut names = self.files.iter().cloned().collect::<BTreeSet<_>>();
        for tree in &self.trees {
            let mut path = root.to_path_buf();
            for part in tree.split('/') {
                path.push(part);
                check_directory(&path)?;
            }
        }
        let mut pending = self.trees.clone();
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(root.join(&directory))? {
                let entry = entry?;
                let part = entry.file_name();
                let part = part
                    .to_str()
                    .ok_or_else(|| invalid("Inventory paths must be UTF-8."))?;
                check_name(part)?;
                let name = format!("{directory}/{part}");
                let metadata = entry.metadata()?;
                if linked(&metadata) {
                    return Err(invalid("Verification inputs cannot be links."));
                } else if metadata.is_dir() {
                    pending.push(name);
                } else if metadata.is_file() {
                    names.insert(name);
                } else {
                    return Err(invalid("Select only regular verification inputs."));
                }
            }
        }
        Ok(names)
    }
}

fn check_name(name: &str) -> io::Result<()> {
    if portable_path(Path::new(name)).as_deref() != Some(name) || name.chars().any(char::is_control)
    {
        return Err(invalid("Use normalized relative POSIX verification paths."));
    }
    Ok(())
}

fn linked(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

fn check_directory(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if linked(&metadata) || !metadata.is_dir() {
        return Err(invalid(
            "Select an existing, unlinked verification directory.",
        ));
    }
    Ok(())
}
