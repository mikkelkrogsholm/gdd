//! Public native code-observation API and CLI controls.

use gdd::code_check::{CodeCheckOptions, PythonRuntime, check_code};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const RUNTIME: &str = r#"{"impl":"cpython","version":"3.11.15","platform":"linux","builtin_names":["sys"],"frozen_names":["os"]}"#;

struct Project {
    dir: tempfile::TempDir,
    model: PathBuf,
    source: PathBuf,
    runtime: PythonRuntime,
}

fn write(path: &Path, json: &Value) {
    fs::write(path, serde_json::to_vec(json).unwrap()).unwrap();
}

impl Project {
    fn new(reach: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let model = dir.path().join("gdd.json");
        let source = dir.path().join("source");
        fs::create_dir(&source).unwrap();
        let mut nodes = json!({"rule.boundary":{"kind":"rule","description":"API boundary","rule":{"category":"architecture",
            "statement":"API must not import storage.","scope":"global","blocking":true,"verification":["python_imports"],
            "constraint":{"relation":"imports","from":"component.api","to":"component.storage","reach":reach,"policy":"forbid"}}}});
        for name in ["api", "middle", "storage"] {
            nodes[format!("component.{name}")] = json!({"kind":"component","description":name});
            fs::write(source.join(format!("{name}.py")), b"pass\n").unwrap();
        }
        write(
            &model,
            &json!({"format":"gdd/0.3","project":{"id":"project.demo","goal":"Check imports","title":"Import check"},
            "nodes":nodes,"edges":[],"record_files":["records.json"]}),
        );
        let ledger = dir.path().join("records.json");
        let mut records =
            json!({"format":"gdd-records/0.2","project_id":"project.demo","records":{}});
        write(&ledger, &records);
        let revision = gdd::bundle::load_model_only(&model)
            .snapshot()
            .unwrap()
            .revision
            .clone();
        for name in ["api", "middle", "storage"] {
            records["records"][format!("binding.{name}")] = json!({"kind":"binding","spec_revision":revision,
                "role":"code","implementation":"implementation.demo","targets":[format!("component.{name}")],
                "resource":format!("{name}.py"),"selector":{"kind":"whole-document"},"status":"planned"});
        }
        write(&ledger, &records);
        Project {
            dir,
            model,
            source,
            runtime: PythonRuntime::from_json(RUNTIME.as_bytes()).unwrap(),
        }
    }
    fn options(&self) -> CodeCheckOptions<'_> {
        CodeCheckOptions {
            root: &self.source,
            implementation: "implementation.demo",
            profile: "python-imports/0.1",
            records: None,
            scope: &[],
            exclude: &[],
            runtime: &self.runtime,
        }
    }
    fn cli(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
        command
            .env("PATH", self.dir.path())
            .arg("check-code")
            .arg(&self.model)
            .arg("--root")
            .arg(&self.source)
            .args([
                "--implementation",
                "implementation.demo",
                "--profile",
                "python-imports/0.1",
            ]);
        command
    }
    fn report(&self) -> Value {
        check_code(&self.model, self.options()).unwrap()
    }
}

#[test]
fn observes_current_bytes_and_shortest_witnesses() {
    let project = Project::new("transitive");
    let clean = project.report();
    assert_eq!(clean["result"], "PASS");
    assert_eq!(clean["files"]["api.py"], gdd::sha256(b"pass\n"));
    assert_eq!(
        clean["code_revision"],
        gdd::canonical_digest(&clean["files"])
    );
    let ledger: Value =
        serde_json::from_slice(&fs::read(project.dir.path().join("records.json")).unwrap())
            .unwrap();
    assert_eq!(
        clean["bindings"]["binding.api"]["record_revision"],
        gdd::canonical_digest(&ledger["records"]["binding.api"])
    );
    let desc: Value = serde_json::from_str(RUNTIME).unwrap();
    assert_eq!(
        clean["advisory"][0]["descriptor_revision"],
        gdd::canonical_digest(&desc)
    );
    assert_eq!(clean["runtime"]["python"], "3.11.15");
    fs::write(project.source.join("api.py"), "import middle").unwrap();
    fs::write(project.source.join("middle.py"), "import storage").unwrap();
    let failed = project.report();
    assert_eq!(failed["result"], "FAIL");
    assert_eq!(failed["checks"][0]["path"].as_array().unwrap().len(), 2);
    fs::write(project.source.join("api.py"), "import storage, middle").unwrap();
    fs::write(project.source.join("other.py"), "import importlib").unwrap();
    let failed = project.report();
    assert_eq!(failed["result"], "FAIL");
    assert_eq!(failed["checks"][0]["path"].as_array().unwrap().len(), 1);
    assert_eq!(failed["checks"][0]["path"][0]["source_file"], "api.py");
    assert_ne!(failed["code_revision"], clean["code_revision"]);
    assert_eq!(failed["spec_revision"], clean["spec_revision"]);
    let schema: Value =
        serde_json::from_str(include_str!("../schemas/code-observation.schema.json")).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&failed)
        .unwrap();
}

#[test]
fn cli_preserves_the_target_and_both_import_sites_without_running_python() {
    let project = Project::new("transitive");
    let sentinel = project.dir.path().join("executed");
    #[cfg(unix)]
    for executable in ["python", "python3"] {
        use std::os::unix::fs::PermissionsExt;
        let shim = project.dir.path().join(executable);
        fs::write(&shim, "#!/bin/sh\n: > \"$PATH/executed\"\nexit 1\n").unwrap();
        fs::set_permissions(shim, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let descriptor = project.dir.path().join("runtime.json");
    fs::write(&descriptor, RUNTIME.replace("3.11.15", "3.12.0")).unwrap();
    let source = format!(
        "open({}, 'w').close()\nif False:\n    'é'; import middle\n",
        json!(sentinel)
    );
    fs::write(project.source.join("api.py"), &source).unwrap();
    fs::write(project.source.join("middle.py"), "\nimport storage").unwrap();
    let run = |explicit: bool, code| {
        let mut command = project.cli();
        if explicit {
            command.arg("--python-runtime").arg(&descriptor);
        }
        let out = command.output().unwrap();
        assert!(!sentinel.exists());
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let path = json!([
        {"from":"component.api","to":"component.middle","source_file":"api.py",
         "line":3,"column":10,"module":"middle","target_file":"middle.py","statement":"import middle"},
        {"from":"component.middle","to":"component.storage","source_file":"middle.py",
         "line":2,"column":0,"module":"storage","target_file":"storage.py","statement":"import storage"}
    ]);
    for explicit in [false, true] {
        let report = run(explicit, 1);
        let check = &report["checks"][0];
        assert_eq!(check["path"], path);
        assert_eq!(
            check["diagnostics"],
            json!([{
                "code":"ARCHITECTURE_VIOLATION","severity":"error",
                "message":"rule.boundary forbids this transitive import path: component.api -> component.middle -> component.storage",
                "location":{"file":"api.py","pointer":"","line":3,"column":10},
                "related_ids":["rule.boundary","component.api","component.storage"]
            }])
        );
    }
    fs::write(
        project.source.join("api.py"),
        format!("{source}type Alias = int\n"),
    )
    .unwrap();
    assert_eq!(
        run(false, 2)["checks"][0]["diagnostics"][0]["code"],
        "CODE_SOURCE_UNPARSEABLE"
    );
    assert_eq!(run(true, 1)["checks"][0]["path"], path);
}

#[test]
fn package_imports_keep_distinct_spellings_but_collapse_identical_edges() {
    let project = Project::new("direct");
    let file = project.dir.path().join("records.json");
    let mut ledger: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    ledger["records"]["binding.storage"]["resource"] = "pkg/".into();
    write(&file, &ledger);
    fs::create_dir(project.source.join("pkg")).unwrap();
    for module in ["__init__", "a", "z"] {
        fs::write(project.source.join(format!("pkg/{module}.py")), "pass").unwrap();
    }
    fs::write(
        project.source.join("api.py"),
        "import pkg.z, pkg.a, pkg.z\nimport pkg.a\nfrom pkg import a, z\n",
    )
    .unwrap();
    let report = project.report();
    let edges = report["edges"].as_array().unwrap();
    let observed: Vec<_> = edges
        .iter()
        .map(|edge| json!([edge["line"], edge["module"], edge["target_file"]]))
        .collect();
    assert_eq!(
        json!(observed),
        json!([
            [1, "pkg.a", "pkg/__init__.py"],
            [1, "pkg.a", "pkg/a.py"],
            [1, "pkg.z", "pkg/__init__.py"],
            [1, "pkg.z", "pkg/z.py"],
            [2, "pkg.a", "pkg/__init__.py"],
            [2, "pkg.a", "pkg/a.py"],
            [3, "pkg", "pkg/__init__.py"],
            [3, "pkg.a", "pkg/__init__.py"],
            [3, "pkg.a", "pkg/a.py"],
            [3, "pkg.z", "pkg/__init__.py"],
            [3, "pkg.z", "pkg/z.py"]
        ])
    );
    assert_eq!(report["imports"].as_array().unwrap().len(), 12);
    assert_eq!(report["result"], "FAIL");
    assert_eq!(report["checks"][0]["path"], json!([edges[0]]));
    fs::write(project.source.join("pkg.py"), "pass").unwrap();
    let ambiguous = project.report();
    assert_eq!(ambiguous["result"], "UNKNOWN");
    assert_eq!(ambiguous["edges"], json!([]));
    assert_eq!(
        ambiguous["checks"][0]["diagnostics"][0]["code"],
        "CODE_IMPORT_UNRESOLVED"
    );
}

#[test]
fn python_transitivity_joins_files_only_through_unambiguous_component_bindings() {
    let project = Project::new("transitive");
    let file = project.dir.path().join("records.json");
    let mut ledger: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    ledger["records"]["binding.middle"]["resource"] = "middle*.py".into();
    write(&file, &ledger);
    fs::write(project.source.join("api.py"), "import middle").unwrap();
    fs::write(project.source.join("middle_other.py"), "import storage").unwrap();
    fs::write(project.source.join("unrelated.py"), "import ?").unwrap();
    let report = project.report();
    assert_eq!(report["result"], "FAIL");
    let check = &report["checks"][0];
    assert_eq!(check["path"][0]["target_file"], "middle.py");
    assert_eq!(check["path"][1]["source_file"], "middle_other.py");
    assert_eq!(check["diagnostics"][0]["code"], "CODE_SOURCE_UNPARSEABLE");
    ledger["records"]["binding.extra"] = ledger["records"]["binding.middle"].clone();
    ledger["records"]["binding.extra"]["resource"] = "middle_other.py".into();
    write(&file, &ledger);
    let ambiguous = project.report();
    assert_eq!(ambiguous["result"], "UNKNOWN");
    assert_eq!(ambiguous["checks"][0]["path"], json!([]));
    assert_eq!(
        ambiguous["checks"][0]["diagnostics"][0]["code"],
        "CODE_BINDING_AMBIGUOUS"
    );
}

#[test]
fn omitted_local_roots_and_secondary_record_admission_are_explicit() {
    let project = Project::new("direct");
    fs::write(project.source.join("api.py"), "import helper, os").unwrap();
    fs::write(project.source.join("helper.py"), "pass").unwrap();
    fs::write(project.source.join("os.py"), "pass").unwrap();
    let excludes = ["h[ae]lp?r.py".into(), "os.py".into()];
    let report = check_code(
        &project.model,
        CodeCheckOptions {
            exclude: &excludes,
            ..project.options()
        },
    )
    .unwrap();
    assert_eq!(report["result"], "UNKNOWN");
    assert_eq!(report["omitted"], json!(["helper.py", "os.py"]));
    let issue = &report["checks"][0]["diagnostics"][0];
    assert_eq!(issue["code"], "CODE_IMPORT_UNRESOLVED");
    assert_eq!(
        issue["location"],
        json!({"file":"api.py","pointer":"","line":1,"column":0})
    );
    for import in report["imports"].as_array().unwrap() {
        assert_eq!(import["external"], import["module"] == "os");
    }
    let ledger = project.dir.path().join("records.json");
    assert_eq!(
        project.report(),
        check_code(
            &project.model,
            CodeCheckOptions {
                records: Some(&ledger),
                ..project.options()
            }
        )
        .unwrap()
    );
    let malformed = project.dir.path().join("malformed.json");
    fs::write(&malformed, "{").unwrap();
    for path in [
        malformed,
        project.dir.path().join("missing"),
        project.source.clone(),
    ] {
        let report = check_code(
            &project.model,
            CodeCheckOptions {
                records: Some(&path),
                ..project.options()
            },
        )
        .unwrap();
        assert_eq!(
            report["checks"][0]["reason"],
            "Additional records must be a supported, schema-valid records document."
        );
        assert_eq!(report["result"], "UNKNOWN");
    }
}

#[cfg(unix)]
#[test]
fn physical_aliases_and_non_unicode_names_preserve_coverage() {
    use std::os::unix::{ffi::OsStrExt, fs::symlink};
    let project = Project::new("direct");
    fs::write(
        project
            .source
            .join(std::ffi::OsStr::from_bytes(b"ignored-\xff.txt")),
        [],
    )
    .unwrap();
    assert_eq!(project.report()["result"], "PASS");
    fs::hard_link(
        project.source.join("api.py"),
        project.source.join("alias.py"),
    )
    .unwrap();
    symlink(&project.source, project.source.join("link")).unwrap();
    let report = project.report();
    assert_eq!(report["result"], "UNKNOWN");
    assert!(report["files"].get("api.py").is_none());
    assert_eq!(report["omitted"], json!(["alias.py", "api.py", "link/"]));
    let diagnostics = report["checks"][0]["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d["code"] == "CODE_BINDING_AMBIGUOUS")
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d["code"] == "CODE_SOURCE_UNAVAILABLE")
    );
}

#[test]
fn cli_exit_codes_and_exclusive_output_follow_report_verdict() {
    let project = Project::new("direct");
    // The same two-hop import that violates a transitive ban clears a direct ban.
    fs::write(project.source.join("api.py"), "import middle").unwrap();
    fs::write(project.source.join("middle.py"), "import storage").unwrap();
    let runtime = project.dir.path().join("runtime.json");
    fs::write(&runtime, RUNTIME).unwrap();
    let output = project.dir.path().join("result.json");
    let run = |output: Option<&Path>| {
        let mut command = project.cli();
        command.arg("--python-runtime").arg(&runtime);
        if let Some(path) = output {
            command.arg("--output").arg(path);
        }
        command.output().unwrap()
    };
    assert!(run(Some(&output)).status.success());
    let original = fs::read(&output).unwrap();
    for (source, code) in [("import storage", 1), ("import importlib", 2), ("pass", 0)] {
        fs::write(project.source.join("api.py"), source).unwrap();
        assert_eq!(run(None).status.code(), Some(code));
    }
    assert_eq!(run(Some(&output)).status.code(), Some(1));
    assert_eq!(fs::read(output).unwrap(), original);
}

#[test]
fn advertised_python_observer_matches_help_and_runtime_selection() {
    let project = Project::new("direct");
    let capabilities = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .arg("capabilities")
        .output()
        .unwrap();
    let info: Value = serde_json::from_slice(&capabilities.stdout).unwrap();
    let observers = info["code_observers"].as_array().unwrap();
    let observer = observers
        .iter()
        .find(|o| o["profile"] == "python-imports/0.1")
        .unwrap();
    assert_eq!(observer["command"], "check-code");
    assert_eq!(observer["language"], "python");
    assert_eq!(observer["scope"], "rule");
    assert_eq!(observer["executes_project_code"], false);
    assert_eq!(observer["runtime_option"], "--python-runtime");
    assert_eq!(observer["incompatible_options"], json!(["--capture"]));
    let output = project.cli().arg("--help").output().unwrap();
    let help = String::from_utf8(output.stdout).unwrap();
    for phrase in [
        "python-imports/0.1",
        "--python-runtime",
        "CPython 3.11.15 Linux aarch64",
        "gdd pdd",
        "cargo test",
    ] {
        assert!(help.contains(phrase), "{phrase}");
    }

    let default: Value = serde_json::from_slice(&project.cli().output().unwrap().stdout).unwrap();
    assert_eq!(default["profile"], observer["profile"]);
    let target = &observer["default_runtime"];
    assert_eq!(target["impl"], "cpython");
    assert_eq!(target["version"], default["runtime"]["python"]);
    assert_eq!(target["platform"], default["advisory"][0]["platform"]);
    assert_eq!(target["architecture"], "aarch64");
    assert_eq!(
        observer["supported_grammars"],
        json!(["3.11", "3.12", "3.13", "3.14"])
    );
    let descriptor = project.dir.path().join("target.json");
    for grammar in observer["supported_grammars"].as_array().unwrap() {
        let version = format!("{}.0", grammar.as_str().unwrap());
        fs::write(&descriptor, RUNTIME.replace("3.11.15", &version)).unwrap();
        let output = project
            .cli()
            .arg(observer["runtime_option"].as_str().unwrap())
            .arg(&descriptor)
            .output()
            .unwrap();
        assert!(output.status.success(), "{version}: {output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["runtime"]["python"], version);
    }

    let unsupported = project
        .cli()
        .args(["--profile", "rust-imports/0.1"])
        .output()
        .unwrap();
    assert_eq!(unsupported.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&unsupported.stdout).unwrap();
    assert_eq!(report["result"], "UNKNOWN");
    assert_eq!(
        report["checks"][0]["diagnostics"][0]["code"],
        "CODE_PROFILE_UNSUPPORTED"
    );
}

#[test]
fn advertised_rust_observer_checks_reviewed_declarations_without_running_cargo() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let cli = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
        command
            .current_dir(dir)
            .env("PATH", dir)
            .env("CARGO", dir.join("absent"));
        command
    };
    let info: Value =
        serde_json::from_slice(&cli().arg("capabilities").output().unwrap().stdout).unwrap();
    let observer = info["code_observers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["language"] == "rust")
        .unwrap();
    assert_eq!(observer["profile"], "rust-package-declarations/0.1");
    assert_eq!(observer["relation"], "declares_package");
    assert_eq!(observer["scope"], "rule");
    assert_eq!(observer["executes_cargo"], false);
    assert_eq!(observer["capture_option"], "--capture");
    assert_eq!(
        observer["incompatible_options"],
        json!(["--python-runtime", "--exclude"])
    );
    assert_eq!(
        observer["required_options"],
        json!([
            "--root",
            "--implementation",
            "--profile",
            "--scope",
            "--capture"
        ])
    );
    for limit in ["non-optional", "runtime calls", "dynamic dispatch"] {
        assert!(observer["limits"].as_str().unwrap().contains(limit));
    }

    // The viewer declares the core. The core has no outgoing dependency.
    let root = dir.canonicalize().unwrap();
    fs::create_dir_all(dir.join("crates/viewer")).unwrap();
    fs::write(dir.join("Cargo.lock"), "# frozen lock\n").unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nmembers=['crates/viewer']\n[package]\nname='core'\nversion='1.0.0'\n",
    )
    .unwrap();
    fs::write(
        dir.join("crates/viewer/Cargo.toml"),
        "[package]\nname='viewer'\nversion='1.0.0'\n[dependencies]\ncore={path='../..'}\n",
    )
    .unwrap();
    let metadata = json!({
        "version":1,"resolve":null,"workspace_root":root,"workspace_members":["ui-id","core-id"],
        "packages":[
            {"id":"core-id","name":"core","manifest_path":root.join("Cargo.toml"),"source":null,"dependencies":[]},
            {"id":"ui-id","name":"viewer","manifest_path":root.join("crates/viewer/Cargo.toml"),"source":null,
             "dependencies":[{"name":"core","source":null,"path":root,"kind":null,"target":null,"rename":null,"optional":false}]}
        ]
    });
    let prepare = || {
        cli()
            .args([
                observer["capture_command"].as_str().unwrap(),
                "--root",
                ".",
                "--metadata",
                "meta.json",
                "--cargo-version",
                "cargo 1.94.0",
                "--output",
                "capture.json",
            ])
            .output()
            .unwrap()
    };
    let mut invalid = metadata.clone();
    invalid["version"] = json!(2);
    write(&dir.join("meta.json"), &invalid);
    assert!(!prepare().status.success());
    assert!(!dir.join("capture.json").exists());
    write(&dir.join("meta.json"), &metadata);
    let out = prepare();
    assert!(out.status.success(), "{out:?}");
    let capture = fs::read(dir.join("capture.json")).unwrap();
    let envelope: Value = serde_json::from_slice(&capture).unwrap();
    assert_eq!(envelope["format"], observer["capture_format"]);
    assert_eq!(envelope["options"], observer["cargo_metadata_options"]);
    assert_eq!(envelope["metadata"], metadata);
    assert_eq!(envelope["cargo_version"], "cargo 1.94.0");
    assert!(!prepare().status.success());
    assert_eq!(fs::read(dir.join("capture.json")).unwrap(), capture);

    // Keep only the two members under test. Refresh the policy pin and
    // binding revisions so an unsupported relation is the only uncertainty.
    let policy = |from: &str, to: &str, relation: &str| {
        let mut rule: Value = serde_json::from_str(include_str!(
            "../verification/architecture/layers/boundary.json"
        ))
        .unwrap();
        rule["from"] = json!(from);
        rule["to"] = json!(to);
        rule["relation"] = json!(relation);
        let bytes = serde_json::to_vec(&rule).unwrap();
        fs::write(dir.join("boundary.json"), &bytes).unwrap();
        let mut model: Value =
            serde_json::from_str(include_str!("../verification/architecture/layers/gdd.json"))
                .unwrap();
        model["sources"]["source.policy"]["revision"]["sha256"] = json!(gdd::sha256(&bytes));
        let path = dir.join("gdd.json");
        write(&path, &model);
        let revision = gdd::bundle::load_model_only(&path)
            .snapshot()
            .unwrap()
            .revision
            .clone();
        let mut ledger: Value = serde_json::from_str(include_str!(
            "../verification/architecture/layers/records.json"
        ))
        .unwrap();
        ledger["records"]
            .as_object_mut()
            .unwrap()
            .retain(|id, record| {
                record["spec_revision"] = json!(revision);
                matches!(id.as_str(), "binding.cli" | "binding.viewer")
            });
        write(&dir.join("records.json"), &ledger);
    };
    let check = |exit| {
        let out = cli()
            .args([
                observer["command"].as_str().unwrap(),
                "gdd.json",
                "--root",
                ".",
                "--implementation",
                "implementation.gdd",
                "--profile",
                observer["profile"].as_str().unwrap(),
                "--scope",
                "rule.headless",
                observer["capture_option"].as_str().unwrap(),
                "capture.json",
            ])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["profile"], observer["profile"]);
        assert_eq!(report["format"], "gdd-package-observation/0.1");
        assert_eq!(
            report["capture_revision"],
            format!("sha256:{}", gdd::sha256(&capture))
        );
        assert!(report.get("runtime").is_none());
        report
    };
    policy("component.core", "component.viewer", "declares_package");
    assert_eq!(check(0)["result"], "PASS");
    policy("component.viewer", "component.core", "declares_package");
    let failed = check(1);
    assert_eq!(failed["result"], "FAIL");
    let witness = &failed["checks"][0]["path"][0];
    assert_eq!(witness["from"], "ui-id");
    assert_eq!(witness["to"], "core-id");
    policy("component.viewer", "component.core", "calls");
    let unsupported = check(2);
    assert_eq!(unsupported["result"], "UNKNOWN");
    assert_eq!(
        unsupported["checks"][0]["diagnostics"][0]["code"],
        "CODE_CONSTRAINT_UNSUPPORTED"
    );
}

#[test]
fn package_checks_reject_incompatible_inputs_and_unknown_profiles_never_select_python() {
    let project = Project::new("direct");
    let rust = || {
        let mut command = project.cli();
        command.args(["--profile", "rust-package-declarations/0.1"]);
        command
    };
    for (mut command, option) in [
        (project.cli(), "--capture"),
        (rust(), "--python-runtime"),
        (rust(), "--exclude"),
    ] {
        let out = command.args([option, "missing"]).output().unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains(option));
    }
    let capture = project.dir.path().join("capture.json");
    fs::write(&capture, "invalid").unwrap();
    for args in [
        &["--scope", "rule.boundary"][..],
        &["--capture", "missing", "--scope", "rule.boundary"],
        &["--capture", capture.to_str().unwrap()],
        &[
            "--capture",
            capture.to_str().unwrap(),
            "--scope",
            "rule.boundary",
        ],
    ] {
        let out = rust().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["result"], "UNKNOWN");
        assert!(report.get("runtime").is_none());
        let code = if args.contains(&"--scope") {
            "CODE_INPUT_UNAVAILABLE"
        } else {
            "CODE_SCOPE_UNRESOLVED"
        };
        assert_eq!(report["checks"][0]["diagnostics"][0]["code"], code);
    }
    for profile in [
        "javascript-imports/0.1",
        "rust-package-declarations/9.9",
        "rust-runtime-calls/0.1",
    ] {
        let out = project
            .cli()
            .args(["--profile", profile, "--python-runtime", "missing"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["profile"], profile);
        assert_eq!(report["result"], "UNKNOWN");
        assert_eq!(
            report["checks"][0]["diagnostics"][0]["code"],
            "CODE_PROFILE_UNSUPPORTED"
        );
        assert!(report.get("runtime").is_none() && report.get("imports").is_none());
    }
}

#[test]
fn omitted_runtime_selects_the_shipped_reference_build() {
    let project = Project::new("direct");
    fs::write(project.source.join("api.py"), "import math").unwrap();
    fs::write(project.source.join("math.py"), "pass").unwrap();
    let default = project.cli().output().unwrap();
    assert!(default.status.success());
    let default: Value = serde_json::from_slice(&default.stdout).unwrap();
    let reference = PythonRuntime::reference().unwrap();
    assert_eq!(
        default,
        check_code(
            &project.model,
            CodeCheckOptions {
                runtime: &reference,
                ..project.options()
            }
        )
        .unwrap()
    );
    assert_eq!(default["runtime"]["python"], "3.11.15");
    assert_eq!(default["imports"][0]["external"], true);
    let info = &default["advisory"][0];
    assert_eq!(info["platform"], "linux");
    assert_eq!(
        info["descriptor_revision"],
        "sha256:abdfb0684230ee45867e94c0cbd30b31d74dd73d692641c09b9deddca0ae5a1b"
    );
    assert!(
        info["message"]
            .as_str()
            .unwrap()
            .contains("GDD ships this reference target")
    );

    let descriptor = project.dir.path().join("target.json");
    fs::write(
        &descriptor,
        include_bytes!("../src/model/code_check/reference-cpython-3.11.15-linux-aarch64.json"),
    )
    .unwrap();
    let run = || {
        project
            .cli()
            .arg("--python-runtime")
            .arg(&descriptor)
            .output()
            .unwrap()
    };
    let explicit = run();
    assert!(explicit.status.success());
    let mut explicit: Value = serde_json::from_slice(&explicit.stdout).unwrap();
    assert_eq!(
        explicit["advisory"][0]["message"],
        "The caller supplied this CPython target. The native observer parses sources with Ruff."
    );
    explicit["advisory"][0]["message"] = info["message"].clone();
    assert_eq!(default, explicit);

    fs::write(&descriptor, RUNTIME).unwrap();
    let custom: Value = serde_json::from_slice(&run().stdout).unwrap();
    assert_eq!(custom["imports"][0]["external"], false);
    assert_ne!(
        custom["advisory"][0]["descriptor_revision"],
        info["descriptor_revision"]
    );
    fs::write(&descriptor, "{}").unwrap();
    let malformed = run();
    assert_eq!(malformed.status.code(), Some(1));
    assert!(malformed.stdout.is_empty());
    assert!(String::from_utf8_lossy(&malformed.stderr).contains("missing field"));
}

#[test]
fn malformed_runtime_descriptors_have_no_fallback() {
    for bad in [
        RUNTIME.replace("3.11.15", "3.15.0"),
        RUNTIME.replace("cpython", "unknown"),
        RUNTIME.replace("linux", " "),
        RUNTIME.replace("\"sys\"", "\"bad/name\""),
        RUNTIME.replace("\"impl\":", "\"impl\":\"cpython\",\"impl\":"),
    ] {
        assert!(PythonRuntime::from_json(bad.as_bytes()).is_err(), "{bad}");
    }
}

#[test]
fn python_rejects_an_ordinal_on_whole_document_bindings() {
    let p = Project::new("direct");
    let file = p.dir.path().join("records.json");
    let mut records: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    records["records"]["binding.api"]["selector"]["ordinal"] = json!(2);
    write(&file, &records);
    assert_eq!(p.report()["result"], "UNKNOWN");
    fs::write(p.source.join("api.py"), "import storage").unwrap();
    assert_eq!(p.report()["result"], "UNKNOWN");
}
