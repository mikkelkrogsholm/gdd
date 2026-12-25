//! Resolve bundle-local paths and read a single set of bytes for each asset.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use super::{
    Asset, Bundle, Diagnostic, Document, DocumentKind, FormatIssue, get_string, invalid, unknown,
};
use crate::input::{self, InputError, Value};
use crate::sha256;

pub(super) struct Reader<'a> {
    primary: Option<&'a Bundle>,
    root: PathBuf,
    seen: BTreeSet<String>,
}

impl<'a> Reader<'a> {
    pub(super) fn new(root: &Path, primary: Option<&'a Bundle>) -> Self {
        Self {
            primary,
            root: root.to_owned(),
            seen: BTreeSet::new(),
        }
    }

    pub(super) fn record_document(
        &mut self,
        relative: &str,
        declarations: Option<&mut BTreeSet<PathBuf>>,
    ) -> Result<Document, Diagnostic> {
        let normalized = self.relative_path(relative)?;
        if let Some(paths) = declarations {
            // Remember even an unreadable or malformed declaration so an
            // explicit alias never retries the same operational input.
            paths.insert(self.root.join(&normalized));
        }
        let asset = self.resolved_asset(normalized, relative)?;
        parse_document(asset, Some(DocumentKind::Records))
    }

    pub(super) fn document(
        &mut self,
        path: &str,
        expected: Option<DocumentKind>,
    ) -> Result<Document, Diagnostic> {
        parse_document(self.asset(path)?, expected)
    }

    pub(super) fn asset(&mut self, path: &str) -> Result<Asset, Diagnostic> {
        let normalized = self.relative_path(path)?;
        self.resolved_asset(normalized, path)
    }

    fn resolved_asset(&mut self, normalized: String, path: &str) -> Result<Asset, Diagnostic> {
        if !self.seen.insert(normalized.clone()) {
            return Err(invalid(
                "ASSET_PATH_INVALID",
                path,
                "",
                "Asset has already been loaded.",
            ));
        }
        self.read_asset(normalized)
    }

    pub(super) fn relative_path(&self, path: &str) -> Result<String, Diagnostic> {
        if path.is_empty() || path.starts_with('/') || path.contains(['\\', ':', '\0']) {
            return Err(invalid(
                "ASSET_PATH_INVALID",
                path,
                "",
                "Expected a relative POSIX path.",
            ));
        }
        let candidate = self.root.join(path);
        let local = resolve_asset_path(&candidate, path)?;
        let relative = local
            .strip_prefix(&self.root)
            .map_err(|_| invalid("ASSET_PATH_INVALID", path, "", "Asset escapes bundle root."))?;
        let normalized = portable_path(relative).ok_or_else(|| {
            invalid(
                "ASSET_PATH_INVALID",
                path,
                "",
                "Asset path must name a valid local file.",
            )
        })?;
        Ok(normalized)
    }

    pub(super) fn read_asset(&self, normalized: String) -> Result<Asset, Diagnostic> {
        // A separate ledger may already be a pinned source. The model revision
        // and the parsed records must refer to the same captured bytes.
        if let Some(primary) = self.primary
            && let Some(root) = primary.path().parent()
            && let Ok(relative) = self.root.join(&normalized).strip_prefix(root)
            && let Some(path) = portable_path(relative)
            && let Some(observed) = primary.captured_asset(&path)
        {
            let asset = observed.map_err(Clone::clone)?;
            return Ok(Asset {
                path: normalized,
                sha256: asset.sha256.clone(),
                bytes: asset.bytes.clone(),
            });
        }
        let bytes = read_regular(&self.root, Path::new(&normalized)).map_err(|error| {
            unknown(
                "SOURCE_UNAVAILABLE",
                &normalized,
                "",
                format!(
                    "Cannot read asset {}: {}.",
                    self.root.join(&normalized).display(),
                    error.to_string().trim_end_matches('.')
                ),
            )
        })?;
        Ok(Asset {
            path: normalized,
            sha256: sha256(&bytes),
            bytes,
        })
    }
}

fn parse_document(asset: Asset, expected: Option<DocumentKind>) -> Result<Document, Diagnostic> {
    let (kind, value) = decode_document(&asset, expected)?;
    Ok(Document { kind, asset, value })
}

pub(super) fn decode_document(
    asset: &Asset,
    expected: Option<DocumentKind>,
) -> Result<(DocumentKind, Value), Diagnostic> {
    let path = &asset.path;
    let value = input::parse(&asset.bytes).map_err(|error| match error {
        InputError::UnsupportedDepth => unknown("FORMAT_UNSUPPORTED", path, "", error.to_string()),
        InputError::DuplicateKey(_) => invalid("YAML_DUPLICATE_KEY", path, "", error.to_string()),
        InputError::Invalid(_) => invalid("YAML_FEATURE_FORBIDDEN", path, "", error.to_string()),
    })?;
    let kind = DocumentKind::from_value(&value);
    if let Some(expected) = expected
        && kind != expected
    {
        if kind == DocumentKind::Other
            && let Some(format) = get_string(&value, "format")
        {
            return Err(unknown("FORMAT_UNSUPPORTED", path, "/format", format));
        }
        let actual = get_string(&value, "format");
        let format_issue = if actual.is_some() {
            FormatIssue::Expected(expected)
        } else {
            FormatIssue::Missing
        };
        return Err(Diagnostic {
            format_issue: Some(format_issue),
            ..invalid(
                "SCHEMA_INVALID",
                path,
                "/format",
                format!(
                    "Expected {}, got {}.",
                    expected.format(),
                    actual.unwrap_or("an invalid format")
                ),
            )
        });
    }
    Ok((kind, value))
}

pub(crate) fn resolve_local(path: &Path) -> Result<PathBuf, Diagnostic> {
    let absolute = std::path::absolute(path).map_err(|error| path_io(path, error))?;
    resolve_asset_path(&absolute, &path.display().to_string())
}

pub(crate) fn portable_path(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        let Component::Normal(part) = component else {
            return None;
        };
        let part = part.to_str()?;
        if part.contains(['\\', ':', '\0']) {
            return None;
        }
        parts.push(part);
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

// Resolve dangling links and dot segments before checking containment. Existing
// paths go through canonicalize for platform-specific spelling and link rules.
fn resolve_asset_path(path: &Path, display: &str) -> Result<PathBuf, Diagnostic> {
    match fs::canonicalize(path) {
        Ok(resolved) => return Ok(resolved),
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(link_or_io(display, error));
        }
        Err(_) => {}
    }

    let mut pending: Vec<OsString> = path.iter().rev().map(OsString::from).collect();
    let mut resolved = PathBuf::new();
    let mut links = 0;
    while let Some(part) = pending.pop() {
        match Path::new(&part).components().next() {
            Some(Component::ParentDir) => {
                resolved.pop();
            }
            Some(Component::Normal(_)) => {
                resolved.push(part);
                match fs::symlink_metadata(&resolved) {
                    Ok(metadata) if metadata.is_symlink() => {
                        links += 1;
                        if links > 40 {
                            return Err(invalid(
                                "ASSET_PATH_INVALID",
                                display,
                                "",
                                "Cannot resolve a symlink loop or chain longer than 40 links.",
                            ));
                        }
                        let destination =
                            fs::read_link(&resolved).map_err(|error| link_or_io(display, error))?;
                        resolved.pop();
                        if destination.is_absolute() {
                            resolved.clear();
                        }
                        pending.extend(destination.iter().rev().map(OsString::from));
                    }
                    Ok(_) => {
                        // Normalize existing prefixes, including their spelling on Windows.
                        resolved = fs::canonicalize(&resolved)
                            .map_err(|error| link_or_io(display, error))?;
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(link_or_io(display, error)),
                }
            }
            Some(Component::Prefix(_) | Component::RootDir) => resolved.push(part),
            _ => {}
        }
    }
    Ok(resolved)
}

fn path_io(path: &Path, error: io::Error) -> Diagnostic {
    link_or_io(&path.display().to_string(), error)
}

fn link_or_io(path: &str, error: io::Error) -> Diagnostic {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) {
        return invalid(
            "ASSET_PATH_INVALID",
            path,
            "",
            format!("Cannot resolve symlink: {error}."),
        );
    }
    #[cfg(windows)]
    if error.raw_os_error() == Some(1921) {
        return invalid(
            "ASSET_PATH_INVALID",
            path,
            "",
            format!("Cannot resolve symlink: {error}."),
        );
    }
    unknown(
        "SOURCE_UNAVAILABLE",
        path,
        "",
        format!("Cannot resolve asset: {error}."),
    )
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn open_regular(root: &Path, relative: &Path) -> io::Result<File> {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags, openat, statat};

    // Open the canonical root and its descendants without following links that
    // may have been substituted after path resolution.
    let mut parent = File::from(rustix::fs::open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )?);
    let mut parts = relative.iter().peekable();
    while let Some(part) = parts.next() {
        let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW;
        if parts.peek().is_none() {
            let stat = statat(&parent, part, AtFlags::SYMLINK_NOFOLLOW)?;
            if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Expected a regular file",
                ));
            }
            let flags = flags | OFlags::NONBLOCK | OFlags::NOCTTY;
            let file = openat(&parent, part, flags, Mode::empty())?;
            return require_regular(File::from(file));
        }
        parent = File::from(openat(
            &parent,
            part,
            flags | OFlags::DIRECTORY,
            Mode::empty(),
        )?);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "Expected a file path",
    ))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn open_regular(root: &Path, relative: &Path) -> io::Result<File> {
    let mut path = root.to_owned();
    for part in relative.iter() {
        path.push(part);
        let metadata = path.symlink_metadata()?;
        #[cfg(windows)]
        let link = {
            use std::os::windows::fs::MetadataExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
            metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        };
        #[cfg(not(windows))]
        let link = metadata.is_symlink();
        if link {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Resource cannot follow symlinks",
            ));
        }
    }
    if !path.symlink_metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected a regular file",
        ));
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    require_regular(options.open(path)?)
}

fn require_regular(file: File) -> io::Result<File> {
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Expected a regular file",
        ));
    }
    Ok(file)
}

pub(crate) fn read_regular(root: &Path, relative: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(root, relative)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}
