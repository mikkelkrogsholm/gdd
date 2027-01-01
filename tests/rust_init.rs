#![cfg(any(target_os = "linux", target_os = "macos", windows))]

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Barrier};

use gdd::{DEFAULT_PROJECT_ID, DEFAULT_TITLE, init_project};
use serde_json::Value;
use sha2::{Digest, Sha256};

fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = dir
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn default_cli_draft_and_receipt_match_the_python_contract() {
    let root = tempfile::tempdir().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root.path())
        .args(["init", "draft"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let receipt: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(receipt["format"], "gdd-init/0.1");
    assert_eq!(receipt["project_id"], "project.new");
    assert_eq!(
        receipt["files"],
        serde_json::json!(["SOURCES.md", "gdd.json", "records.json"])
    );
    assert_eq!(receipt["model"], "PASS");
    assert_eq!(receipt["readiness"], "FAIL");
    assert_eq!(
        receipt["spec_revision"],
        "sha256:054f290a76fbd050a10fa4223e5539254218cecc5876d4d27632be825ce3efea"
    );
    let output = root.path().join("draft").canonicalize().unwrap();
    assert_eq!(
        Path::new(receipt["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        output
    );
    assert_eq!(
        Path::new(receipt["manifest"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        output.join("gdd.json")
    );

    assert_eq!(files_in(root.path()), ["draft"]);
    assert_eq!(
        files_in(&output),
        ["SOURCES.md", "gdd.json", "records.json"]
    );
    for (name, expected) in [
        (
            "SOURCES.md",
            include_bytes!("../templates/project/SOURCES.md").as_slice(),
        ),
        (
            "records.json",
            include_bytes!("../templates/project/records.json").as_slice(),
        ),
    ] {
        assert_eq!(fs::read(output.join(name)).unwrap(), expected);
    }
    // The Python initializer re-encodes the model with multiline JSON arrays.
    let model = fs::read(output.join("gdd.json")).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(model)),
        "d97bea80393b8e2050e038ab572f42a8bff08c094c1a450b6c128b38e7c85f62"
    );
}

#[test]
fn custom_cli_draft_preserves_unicode_and_escapes() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("draft");
    let title = "Dansk ø 🦀 \"quoted\"\\\nnext\tline\u{2028}\u{b}";
    let project_id = "alpha_9.2-beta";
    let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .args(["init", "--title", title, "--project-id", project_id])
        .arg(&output)
        .output()
        .unwrap();
    assert!(result.status.success());
    let receipt: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(receipt["project_id"], project_id);
    assert_eq!(
        receipt["spec_revision"],
        "sha256:4455e967f4a568cf5a52dba71de30af214e0c29a88901139d90f36c099b4813f"
    );

    // File hashes computed from the Python starter with these same arguments.
    for (name, expected) in [
        (
            "SOURCES.md",
            "b6a5f24cc82513ed9481872fab06c2ba8b427aa91ae492f571d60bb2941d3b3b",
        ),
        (
            "gdd.json",
            "7735c8c78ae9955787ecd4ca3f916f55b25a965ebf2963cfc61a80e2aabcc1b5",
        ),
        (
            "records.json",
            "dd81a4ea9da5d8609b56f749f36443ae545e581134a1ec30d66d7dc4725d3563",
        ),
    ] {
        let bytes = fs::read(output.join(name)).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), expected);
    }
    let model: Value = serde_json::from_slice(&fs::read(output.join("gdd.json")).unwrap()).unwrap();
    assert_eq!(model["project"]["title"], title);
}

#[test]
fn invalid_arguments_and_missing_parent_leave_no_files() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("draft");
    for id in [
        "",
        "Project.invalid",
        "project.invalid\n",
        "invalid space",
        "project.",
        "p..q",
        "é",
    ] {
        let error = init_project(&output, id, DEFAULT_TITLE).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{id:?}");
    }
    for title in ["", " \n\t", "\u{1c}\u{a0}\u{2003}"] {
        let error = init_project(&output, DEFAULT_PROJECT_ID, title).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput, "{title:?}");
    }
    let nul = root.path().join("nul\0path");
    let error = init_project(&nul, DEFAULT_PROJECT_ID, DEFAULT_TITLE).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    let error = init_project(
        &root.path().join("missing").join("draft"),
        DEFAULT_PROJECT_ID,
        DEFAULT_TITLE,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert!(files_in(root.path()).is_empty());
}

#[test]
fn existing_file_and_directory_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("file");
    fs::write(&file, "keep file").unwrap();
    let dir = root.path().join("dir");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("keep"), "keep directory").unwrap();

    for path in [&file, &dir] {
        let error = init_project(path, DEFAULT_PROJECT_ID, DEFAULT_TITLE).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(fs::read(&file).unwrap(), b"keep file");
    assert_eq!(fs::read(dir.join("keep")).unwrap(), b"keep directory");
    assert_eq!(files_in(root.path()), ["dir", "file"]);
    assert_eq!(files_in(&dir), ["keep"]);
}

#[cfg(unix)]
#[test]
fn parent_symlinks_are_resolved_and_destination_symlinks_are_preserved() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().unwrap();
    let actual = root.path().join("actual");
    fs::create_dir(&actual).unwrap();
    let alias = root.path().join("alias");
    symlink(&actual, &alias).unwrap();
    let missing = root.path().join("missing");
    let dangling = root.path().join("dangling");
    symlink(&missing, &dangling).unwrap();

    for path in [&alias, &dangling] {
        let error = init_project(path, DEFAULT_PROJECT_ID, DEFAULT_TITLE).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(fs::read_link(&alias).unwrap(), actual);
    assert_eq!(fs::read_link(&dangling).unwrap(), missing);
    assert!(!missing.exists());

    let receipt = init_project(&alias.join("draft"), DEFAULT_PROJECT_ID, DEFAULT_TITLE).unwrap();
    assert_eq!(
        Path::new(&receipt.path),
        actual.canonicalize().unwrap().join("draft")
    );
    assert_eq!(files_in(root.path()), ["actual", "alias", "dangling"]);
}

#[test]
fn competing_initializations_publish_one_complete_bundle() {
    let root = tempfile::tempdir().unwrap();
    let output = root.path().join("draft");
    let barrier = Arc::new(Barrier::new(8));
    let attempts: Vec<_> = (0..8)
        .map(|index| {
            let barrier = barrier.clone();
            let output = output.clone();
            std::thread::spawn(move || {
                barrier.wait();
                init_project(&output, &format!("project.{index}"), DEFAULT_TITLE)
            })
        })
        .collect();

    let mut winners = Vec::new();
    for attempt in attempts {
        match attempt.join().unwrap() {
            Ok(receipt) => winners.push(receipt),
            Err(error) => assert_eq!(error.kind(), ErrorKind::AlreadyExists),
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(files_in(root.path()), ["draft"]);
    assert_eq!(
        files_in(&output),
        ["SOURCES.md", "gdd.json", "records.json"]
    );
    let model: Value = serde_json::from_slice(&fs::read(output.join("gdd.json")).unwrap()).unwrap();
    let records: Value =
        serde_json::from_slice(&fs::read(output.join("records.json")).unwrap()).unwrap();
    assert_eq!(model["project"]["id"], winners[0].project_id);
    assert_eq!(records["project_id"], winners[0].project_id);

    // A retry with the winning ID must leave subsequent edits alone.
    let files = ["SOURCES.md", "gdd.json", "records.json"];
    let edited = files.map(|name| {
        let path = output.join(name);
        let mut bytes = fs::read(&path).unwrap();
        bytes.extend_from_slice(b"\n\n");
        fs::write(path, &bytes).unwrap();
        bytes
    });
    let retry = init_project(&output, &winners[0].project_id, DEFAULT_TITLE).unwrap_err();
    assert_eq!(retry.kind(), ErrorKind::AlreadyExists);
    assert_eq!(files_in(root.path()), ["draft"]);
    assert_eq!(files_in(&output), files);
    for (name, expected) in files.into_iter().zip(edited) {
        assert_eq!(fs::read(output.join(name)).unwrap(), expected);
    }
}

#[test]
fn wiki_starter_is_navigable_before_the_first_build() {
    let root = tempfile::tempdir().unwrap();
    let draft = root.path().join("draft");
    let receipt = gdd::init_project_with_wiki(&draft, "project.first", "First project").unwrap();
    for file in receipt.files {
        assert!(draft.join(file).is_file(), "{file}");
    }
    let manifest = draft.join("gdd.json");
    let report = gdd::knowledge::knowledge_index(&manifest).unwrap();
    assert_eq!(report.project_id, "project.first");
    assert_eq!(
        report.spec_revision.as_deref(),
        Some(receipt.spec_revision.as_str())
    );
    assert!(
        report
            .links
            .iter()
            .any(|l| l.kind == "graph-reference" && l.target == "action.main")
    );
    assert!(
        report
            .links
            .iter()
            .any(|l| l.kind == "wiki-link" && l.target == "question.scope")
    );
    let graph = fs::read_to_string(draft.join("gdd-graph.md")).unwrap();
    assert!(graph.contains("gdd-question-question.scope"));
    assert!(graph.contains("wiki/project.md"));
    assert!(gdd::init_project_with_wiki(&draft, "project.first", "Existing").is_err());
}

#[test]
fn discovery_works_outside_a_project_and_matches_real_commands() {
    let dir = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        out.stdout
    };
    let info: Value = serde_json::from_slice(&invoke(&["capabilities"])).unwrap();
    let schema: Value =
        serde_json::from_str(include_str!("../schemas/capabilities.schema.json")).unwrap();
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .unwrap();
    validator.validate(&info).unwrap();
    assert_eq!(
        info["focus"]["supervised_brief"],
        "gdd focus brief MODEL --run RUN --package PACKAGE --attempt ATTEMPT"
    );
    let mut previous = info.clone();
    previous["focus"]["supervised_brief"] = Value::Null;
    assert!(!validator.is_valid(&previous));
    previous["focus"]
        .as_object_mut()
        .unwrap()
        .remove("supervised_brief");
    previous.as_object_mut().unwrap().remove("code_observers");
    previous
        .as_object_mut()
        .unwrap()
        .remove("code_check_alternatives");
    previous.as_object_mut().unwrap().remove("pdd");
    for (field, name) in [
        ("completion_field", "completion"),
        ("snapshot_reads_field", "snapshot_reads"),
        (
            "acceptance_implementation_policy_field",
            "implementation_policy",
        ),
    ] {
        assert_eq!(info["focus"][field], name);
        previous["focus"].as_object_mut().unwrap().remove(field);
    }
    validator.validate(&previous).unwrap();
    assert_eq!(info["tool"]["version"], env!("CARGO_PKG_VERSION"));
    let version = String::from_utf8(invoke(&["--version"])).unwrap();
    assert_eq!(version.trim(), concat!("gdd ", env!("CARGO_PKG_VERSION")));
    let overview = String::from_utf8(invoke(&["--help"])).unwrap();
    for (heading, example) in [
        ("Model", "gdd impact MODEL --scope action.reserve"),
        (
            "Verify",
            "gdd pdd MODEL --scope action.reserve --require-evidence",
        ),
        (
            "Coordinate",
            "gdd work MODEL --run RUN --scope action.reserve",
        ),
    ] {
        assert!(overview.lines().any(|line| line.starts_with(heading)));
        assert!(overview.contains(example));
    }
    for command in info["commands"].as_array().unwrap() {
        let name = command.as_str().unwrap();
        assert!(
            overview
                .lines()
                .any(|line| line.split_whitespace().next() == Some(name)),
            "{name}"
        );
        invoke(&[name, "--help"]);
    }
    let observers = info["code_observers"].as_array().unwrap();
    let profiles = observers
        .iter()
        .map(|o| o["profile"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        profiles,
        [
            "python-imports/0.1",
            "rust-package-declarations/0.1",
            "blood/0.1"
        ]
    );
    let check = String::from_utf8(invoke(&["check-code", "--help"])).unwrap();
    for observer in observers {
        assert_eq!(observer["command"], "check-code");
        assert_eq!(observer["executes_project_code"], false);
        for field in ["profile", "inputs", "limits"] {
            assert!(check.contains(observer[field].as_str().unwrap()), "{field}");
        }
        for option in observer["required_options"].as_array().unwrap() {
            assert!(check.contains(option.as_str().unwrap()), "{option}");
        }
    }
    let routes = info["code_check_alternatives"].as_array().unwrap();
    for command in [
        "gdd graphify align",
        "--mapping",
        "gdd guard check",
        "gdd pdd",
        "cargo test",
    ] {
        assert!(
            routes
                .iter()
                .any(|route| route.as_str().unwrap().contains(command)),
            "{command}"
        );
        assert!(check.contains(command), "{command}");
    }
    assert!(check.contains("no approval"));
    let capture = String::from_utf8(invoke(&["capture-cargo", "--help"])).unwrap();
    let workflow = observers[1]["capture_workflow"].as_str().unwrap();
    assert!(check.contains(workflow) && capture.contains(workflow));
    for phrase in [
        "cargo metadata --offline --locked --format-version 1 --no-deps",
        "gdd capture-cargo --root . --metadata meta.json",
        "--cargo-version \"$(cargo --version)\" --output capture.json",
        "Review and pin",
    ] {
        assert!(workflow.contains(phrase), "{phrase}");
    }
    let pdd = &info["pdd"];
    assert_eq!(pdd["language_independent"], true);
    assert_eq!(pdd["check_execution"], "host");
    assert_eq!(pdd["rust_test_example"], "cargo test");
    let help = String::from_utf8(invoke(&["pdd", "--help"])).unwrap();
    for phrase in ["language-independent", "host", "cargo test", "UNKNOWN"] {
        assert!(help.contains(phrase), "{phrase}");
    }
    let routes = info["focus"]["routes"].as_array().unwrap();
    let harness = routes.iter().find(|r| r["id"] == "docker-codex").unwrap();
    assert_eq!(harness["harness_field"], "agents.<name>.harness.type");
    assert_eq!(harness["model_field"], "agents.<name>.harness.model");
    assert_eq!(harness["token_enforcement"], "codex-rollout-budget");
    assert_eq!(harness["hard_token_limit"], false);
    assert_eq!(info["focus"]["codex_transport_field"], "codex_transport");
    assert_eq!(
        info["focus"]["checkpoint_policy_field"],
        "checkpoint_review"
    );
    assert_eq!(
        info["focus"]["codex_transports"],
        serde_json::json!(["exec", "app-server", "app-server-files"])
    );
    assert_eq!(info["focus"]["codex_file_transport"]["worker_shell"], false);
    assert_eq!(
        info["focus"]["codex_file_transport"]["workspace_access"],
        "package-file-tools"
    );
    for subcommand in ["run", "preview", "preflight"] {
        let help = String::from_utf8(invoke(&["focus", subcommand, "--help"])).unwrap();
        assert!(help.contains("gdd focus doctor"));
        assert!(help.contains("codex_transport=app-server"));
        assert!(help.contains("app-server-files"));
        if subcommand == "preview" {
            assert!(help.contains("draft contract"));
        }
    }
    assert!(files_in(dir.path()).is_empty());
    invoke(&["init", "project", "--wiki"]);
    let model: Value =
        serde_json::from_slice(&fs::read(dir.path().join("project/gdd.json")).unwrap()).unwrap();
    assert_eq!(model["format"], info["default_model_format"]);
    assert!(
        info["model_formats"]
            .as_array()
            .unwrap()
            .contains(&model["format"])
    );
}

#[test]
#[cfg(unix)]
fn discovery_does_not_launch_tools_or_workers() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("launched");
    for tool in [
        "codex", "docker", "cargo", "rustc", "graphify", "python", "python3",
    ] {
        let path = dir.path().join(tool);
        fs::write(&path, "#!/bin/sh\necho \"$0\" >> \"$MARKER\"\nexit 1\n").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    for args in [
        &["--help"][..],
        &["capabilities"],
        &["check-code", "--help"],
        &["capture-cargo", "--help"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(dir.path())
            .env("PATH", dir.path())
            .env("CARGO", dir.path().join("cargo"))
            .env("MARKER", &marker)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?} {out:?}");
        assert!(
            !marker.exists(),
            "{args:?} launched {:?}",
            fs::read_to_string(&marker)
        );
    }
}

#[test]
fn skill_and_cli_offer_the_same_focused_read() {
    let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .arg("capabilities")
        .output()
        .unwrap();
    let info: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        info["pdd"]["formats"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "focus")
    );
    let skill = include_str!("../skills/gdd/SKILL.md");
    assert!(skill.contains("gdd pdd MODEL --scope ID --format focus"));
    assert!(skill.contains("UNKNOWN") && skill.contains("simpler"));
}

#[test]
fn observer_discovery_and_skill_match_the_three_traversals() {
    let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(output.status.success());
    let info: Value = serde_json::from_slice(&output.stdout).unwrap();
    let skill = include_str!("../skills/gdd/SKILL.md");
    let rows = info["code_observers"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (profile, relation, unit, reach) in [
        (
            "python-imports/0.1",
            "imports",
            "component",
            "direct, transitive",
        ),
        (
            "rust-package-declarations/0.1",
            "declares_package",
            "package",
            "direct, transitive",
        ),
        ("blood/0.1", "calls", "function", "direct"),
    ] {
        let row = rows.iter().find(|r| r["profile"] == profile).unwrap();
        assert_eq!(row["relation"], relation);
        assert_eq!(row["traversal_unit"], unit);
        assert_eq!(
            row["reach"],
            serde_json::json!(reach.split(", ").collect::<Vec<_>>())
        );
        let matches = |doc: &str| {
            doc.lines()
                .any(|line| line == format!("| `{profile}` | {unit} | {reach} |"))
        };
        assert!(matches(skill));
        assert!(!matches(&skill.replace(profile, "retired")));
    }
    assert!(skill.contains("capture-cargo --root . --cargo "));
    assert!(gdd::observation::ban_profile("unsupported/1").is_none());
}
