//! Text editing for a worker with no shell access.
use crate::bundle::open_regular;
use crate::focus::contract::FileScope;
use crate::focus::local_host::safe_resource;
use crate::focus::{Json, invalid, io, json};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs::Permissions;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const MAX_FILE_BYTES: usize = 256 * 1024;
const MAX_READ_BYTES: usize = 32 * 1024;
pub(super) const MAX_CALLS: usize = 16;
pub(super) const NAMESPACE: &str = "gdd_focus";
pub(super) const INSTRUCTIONS: &str = "\n\nThis package uses Focus file tools. Use gdd_focus.read_files for related reads in one call. Use a literal contains search or a line range for long files. Use gdd_focus.replace_text to make exact, unique text replacements. Only the listed UTF-8 files are available. The worker has no shell. The host runs the approved tests independently after the turn, so finish once your edits are written. Report any check you could not perform.";

pub(super) fn definitions() -> Json {
    json!([{"type":"namespace","name":NAMESPACE,"description":"File access for the current Focus package.","tools":[
        {
            "type":"function","name":"read_files","deferLoading":false,
            "description":"Read exact text from approved files. Batch related reads. Line numbers start at 1. For a long file, request a line range or a literal contains search with surrounding lines.",
            "inputSchema":{"type":"object","additionalProperties":false,"required":["files"],
                "properties":{"files":{"type":"array","minItems":1,"maxItems":8,"items":{
                    "type":"object","additionalProperties":false,"required":["path"],
                    "properties":{"path":{"type":"string"},"contains":{"type":"string"},
                        "start_line":{"type":"integer","minimum":1},
                        "line_count":{"type":"integer","minimum":1,"maximum":400}}
                }}}}
        },
        {
            "type":"function","name":"replace_text","deferLoading":false,
            "description":"Replace exact, unique text in approved writable files. Multiple edits to a file apply in order. Include enough surrounding text to make each match unique.",
            "inputSchema":{"type":"object","additionalProperties":false,"required":["edits"],
                "properties":{"edits":{"type":"array","minItems":1,"maxItems":16,"items":{
                    "type":"object","additionalProperties":false,"required":["path","old","new"],
                    "properties":{"path":{"type":"string"},"old":{"type":"string"},"new":{"type":"string"}}
                }}}}
        }
    ]}])
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadBatch {
    files: Vec<ReadFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadFile {
    path: String,
    start_line: Option<usize>,
    line_count: Option<usize>,
    contains: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EditBatch {
    edits: Vec<Edit>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    path: String,
    old: String,
    new: String,
}

fn text(root: &Path, path: &str) -> io::Result<(String, Permissions)> {
    if !safe_resource(path) {
        return Err(invalid("Expected a normalized package file path."));
    }
    let file = open_regular(root, Path::new(path))
        .map_err(|_| invalid("Expected an existing regular file without symbolic links."))?;
    let metadata = file.metadata()?;
    if metadata.nlink() != 1 {
        return Err(invalid("Linked files are unavailable to the worker."));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE_BYTES || bytes.contains(&0) {
        return Err(invalid(
            "The file exceeds the text tool limit or is binary.",
        ));
    }
    let content = String::from_utf8(bytes).map_err(|_| invalid("Expected UTF-8 text."))?;
    Ok((content, metadata.permissions()))
}

fn excerpt(request: &ReadFile, content: &str) -> io::Result<Json> {
    let lines: Vec<_> = content.split_inclusive('\n').collect();
    let start = request.start_line.unwrap_or(1);
    let count = request.line_count.unwrap_or(400);
    if start == 0 || count == 0 || count > 400 || request.contains.as_deref() == Some("") {
        return Err(invalid(
            "Use a positive start line, at most 400 lines, and a nonempty search.",
        ));
    }
    let mut excerpts = Vec::new();
    if let Some(needle) = &request.contains {
        let hits: Vec<_> = lines
            .iter()
            .enumerate()
            .skip(start - 1)
            .filter_map(|(index, line)| line.contains(needle).then_some(index))
            .take(9)
            .collect();
        if hits.len() > 8 {
            return Err(invalid(
                "More than eight search matches. Use a more specific literal.",
            ));
        }
        let mut end = 0;
        for index in hits {
            let first = index.saturating_sub(8).max(end).max(start - 1);
            end = (index + 9).min(lines.len());
            if first < end {
                excerpts.push(json!({"first_line":first + 1,"text":lines[first..end].concat()}));
            }
        }
    } else {
        let first = (start - 1).min(lines.len());
        let end = (first + count).min(lines.len());
        excerpts.push(json!({"first_line":start,"text":lines[first..end].concat()}));
    }
    Ok(json!({"path":request.path,"line_count":lines.len(),"excerpts":excerpts}))
}

fn read(root: &Path, scope: &FileScope, batch: ReadBatch) -> io::Result<String> {
    if !(1..=8).contains(&batch.files.len()) {
        return Err(invalid("Request one to eight approved files or excerpts."));
    }
    let mut result = Vec::new();
    for request in batch.files {
        if !scope.readable(&request.path) {
            return Err(invalid(
                "The file is outside the package read and write lists.",
            ));
        }
        let (content, _) = text(root, &request.path)?;
        result.push(excerpt(&request, &content)?);
    }
    let result = serde_json::to_string(&result)?;
    if result.len() > MAX_READ_BYTES {
        return Err(invalid(
            "Read output is too large. Request smaller excerpts.",
        ));
    }
    Ok(result)
}

fn changes(
    root: &Path,
    scope: &FileScope,
    batch: EditBatch,
) -> io::Result<BTreeMap<String, (String, Permissions)>> {
    if !(1..=16).contains(&batch.edits.len()) {
        return Err(invalid("Request one to sixteen exact text replacements."));
    }
    let mut files = BTreeMap::new();
    for Edit { path, old, new } in batch.edits {
        if !scope.write.contains(&path) || old.is_empty() || new.contains('\0') {
            return Err(invalid(
                "Use an approved write path and a nonempty exact match.",
            ));
        }
        let (content, _) = match files.entry(path) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let original = text(root, entry.key())?;
                entry.insert(original)
            }
        };
        let first = content
            .find(&old)
            .ok_or_else(|| invalid("The exact match was not found. Read the current text."))?;
        let first_character = old.chars().next().expect("nonempty match").len_utf8();
        if content[first + first_character..].contains(&old) {
            return Err(invalid(
                "The match is ambiguous. Include more surrounding text.",
            ));
        }
        if content.len() - old.len() + new.len() > MAX_FILE_BYTES {
            return Err(invalid("The replacement exceeds the file size limit."));
        }
        content.replace_range(first..first + old.len(), &new);
    }
    Ok(files)
}

fn reply(success: bool, text: &str) -> Json {
    json!({"success":success,"contentItems":[{"type":"inputText","text":text}]})
}

pub(super) fn denied(message: &str) -> Json {
    reply(false, message)
}

pub(super) fn call(root: &Path, scope: &FileScope, params: &Json) -> io::Result<Json> {
    let args = &params["arguments"];
    if params["namespace"] != NAMESPACE {
        return Ok(denied("Use an approved Focus file tool."));
    }
    if params["tool"] == "read_files" {
        let result = serde_json::from_value(args.clone())
            .map_err(io::Error::from)
            .and_then(|batch| read(root, scope, batch));
        return Ok(match result {
            Ok(result) => reply(true, &result),
            Err(error) => denied(&error.to_string()),
        });
    }
    if params["tool"] != "replace_text" {
        return Ok(denied("Use an approved Focus file tool."));
    }
    let files = match serde_json::from_value(args.clone())
        .map_err(io::Error::from)
        .and_then(|batch| changes(root, scope, batch))
    {
        Ok(files) => files,
        Err(error) => return Ok(denied(&error.to_string())),
    };
    let mut staged = Vec::new();
    for (name, (content, permissions)) in files {
        let destination = root.join(name);
        let parent = destination.parent().expect("approved file has a parent");
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.as_file().set_permissions(permissions)?;
        file.write_all(content.as_bytes())?;
        file.as_file().sync_all()?;
        staged.push((file, destination));
    }
    for (file, destination) in staged {
        file.persist(destination)?;
    }
    Ok(reply(true, "Replacements written in the worker workspace."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn file_tools_reject_links_unapproved_paths_and_ambiguous_edits() {
        let directory = tempfile::tempdir().unwrap();
        let outside = directory.path().join("outside");
        let root = directory.path().join("workspace");
        fs::create_dir(&root).unwrap();
        fs::write(&outside, "external").unwrap();
        fs::write(root.join("read.txt"), "reference").unwrap();
        fs::write(root.join("write.txt"), "ÆÆÆ\nmarker\n").unwrap();
        fs::set_permissions(root.join("write.txt"), Permissions::from_mode(0o750)).unwrap();
        fs::hard_link(&outside, root.join("hard")).unwrap();
        symlink(&outside, root.join("sym")).unwrap();
        let scope = FileScope {
            read: ["read.txt".to_owned()].into(),
            write: ["hard", "sym", "write.txt", "../outside"]
                .map(str::to_owned)
                .into(),
        };
        let tool = |name, arguments| {
            call(
                &root,
                &scope,
                &json!({"tool":name,"namespace":NAMESPACE,"arguments":arguments}),
            )
            .unwrap()
        };
        for path in [
            "hard",
            "sym",
            "../outside",
            "outside",
            "write.txt/../read.txt",
        ] {
            assert_eq!(
                tool("read_files", json!({"files":[{"path":path}]}))["success"],
                false
            );
        }
        for (path, old) in [
            ("hard", "external"),
            ("sym", "external"),
            ("../outside", "external"),
            ("read.txt", "reference"),
            ("write.txt", "ÆÆ"),
            ("write.txt", "missing"),
        ] {
            let result = tool(
                "replace_text",
                json!({"edits":[
                    {"path":"write.txt","old":"marker","new":"first"},
                    {"path":path,"old":old,"new":"second"}
                ]}),
            );
            assert_eq!(result["success"], false, "{path}: {result}");
            assert_eq!(
                fs::read_to_string(root.join("write.txt")).unwrap(),
                "ÆÆÆ\nmarker\n"
            );
        }
        let result = tool(
            "read_files",
            json!({"files":[{"path":"write.txt","contains":"marker"}]}),
        );
        assert_eq!(result["success"], true);
        assert!(
            result["contentItems"][0]["text"]
                .as_str()
                .unwrap()
                .contains("marker")
        );
        let result = tool(
            "replace_text",
            json!({"edits":[{"path":"write.txt","old":"marker","new":"updated"}]}),
        );
        assert_eq!(result["success"], true);
        assert_eq!(
            fs::read_to_string(root.join("write.txt")).unwrap(),
            "ÆÆÆ\nupdated\n"
        );
        assert_eq!(
            fs::metadata(root.join("write.txt")).unwrap().mode() & 0o777,
            0o750
        );
        assert_eq!(fs::read_to_string(outside).unwrap(), "external");
        assert_eq!(
            fs::read_to_string(root.join("read.txt")).unwrap(),
            "reference"
        );
    }
}
