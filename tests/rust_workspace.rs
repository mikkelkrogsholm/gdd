//! Independent counterexamples for the contracts in verification/workspaces.
use gdd::workspace::{self, Options, Reader};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

fn write(path: impl AsRef<Path>, data: &Value) {
    fs::write(path, serde_json::to_vec_pretty(data).unwrap()).unwrap();
}

fn fixture(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join("model.gdd.json"),
        include_bytes!("../examples/pdd/model.gdd.json"),
    )
    .unwrap();
    fs::write(
        dir.join("records.json"),
        include_bytes!("../examples/pdd/records.json"),
    )
    .unwrap();
    fs::write(
        dir.join("service.rs"),
        b"pub fn matches(a:u8,b:u8)->bool{a==b}",
    )
    .unwrap();
}

fn command(dir: &Path, program: &str, index: Option<&Path>) -> Command {
    let mut cmd = Command::new(program);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(name);
        }
    }
    if let Some(path) = index {
        cmd.env("GIT_INDEX_FILE", path);
    }
    cmd.current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", dir.join("empty.gitconfig"));
    cmd
}

fn git(dir: &Path, args: &[&str]) -> String {
    git_index(dir, args, None)
}

fn git_index(dir: &Path, args: &[&str], index: Option<&Path>) -> String {
    let output = command(dir, "git", index)
        .args([
            "-c",
            "user.name=Workspace test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn run(root: &Path, args: &[&str], code: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root)
        .arg("workspace")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn action(alias: &str) -> String {
    format!("{alias}::action.match")
}
fn link(from: &str, to: &str) -> Value {
    json!({"id":format!("edge.{from}.{to}"),"from":action(from),"to":action(to),"relation":"calls","basis":"declared","source":"reviewed fixture"})
}
fn registry(aliases: &[&str]) -> Value {
    let mut data = json!({"format":"gdd-workspace/0.1","id":"workspace.test","repositories":{},"graphs":{},"links":[]});
    for alias in aliases {
        data["repositories"][alias] = json!({"path":alias,"revision":"worktree"});
        data["graphs"][alias] = json!({"repository":alias,"model":"model.gdd.json",
            "bindings":{"action.match":{"path":"service.rs","symbol":"matches"}}});
    }
    data
}
fn build(root: &Path, data: &Value, dir: &str) -> Reader {
    let path = root.join("workspace.json");
    write(&path, data);
    workspace::build(&path, &root.join(dir), None).unwrap()
}

#[test]
fn pinned_repositories() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = root.join("app");
    let lib = root.join("lib");
    fixture(&app.join("ui"));
    fixture(&app.join("api"));
    fixture(&lib);
    // Publishing a root manifest must not require unrelated Git entries.
    #[cfg(unix)]
    std::os::unix::fs::symlink("missing", lib.join("unrelated")).unwrap();
    for repo in [&app, &lib] {
        git(repo, &["init", "-q"]);
        git(repo, &["add", "."]);
        git(repo, &["commit", "-qm", "First"]);
    }
    let app_commit = git(&app, &["rev-parse", "HEAD"]);
    let pin = git(&lib, &["rev-parse", "HEAD"]);
    let original = git(&lib, &["show", "HEAD:service.rs"]);
    fs::write(lib.join("service.rs"), "replacement").unwrap();
    git(&lib, &["commit", "-qam", "Next"]);
    fs::write(app.join("ui/service.rs"), "dirty").unwrap();
    let mut data = registry(&["ui", "api", "lib"]);
    data["repositories"] =
        json!({"app":{"path":"app","revision":"HEAD"},"lib":{"path":"lib","revision":pin}});
    for alias in ["ui", "api"] {
        data["graphs"][alias] = json!({"repository":"app","model":format!("{alias}/model.gdd.json"),
            "bindings":{"action.match":{"path":format!("{alias}/service.rs"),"symbol":"matches"}}});
    }
    data["links"] = json!([link("ui", "api"), link("api", "lib")]);
    data["products"] = json!({"product.customer":{"title":"Customer","roots":[action("ui")]},
        "product.partner":{"title":"Partner","roots":[action("api"),action("ui")]}});
    write(root.join("workspace.json"), &data);
    let summary = run(root, &["build", "workspace.json", "--output", "index"], 0);
    assert_eq!(summary, run(root, &["overview", "index"], 0));
    let graphs = &summary["index"]["graphs"];
    assert_eq!(graphs["ui"]["revision"], app_commit);
    assert_eq!(graphs["api"]["revision"], app_commit);
    assert_eq!(graphs["lib"]["revision"], pin);
    let mut reader = Reader::open(
        root.join("index").to_str().unwrap(),
        summary["revision"].as_str(),
    )
    .unwrap();
    let result = workspace::impact(&mut reader, &[action("lib")], Options::default()).unwrap();
    assert!(result.complete);
    assert_eq!(
        result.path(&action("ui")).unwrap(),
        ["lib::action.match", "api::action.match", "ui::action.match"]
    );
    assert_eq!(
        result.products.keys().collect::<Vec<_>>(),
        ["product.customer", "product.partner"]
    );
    assert_eq!(
        result.requirements,
        ["api::rule.variant", "lib::rule.variant", "ui::rule.variant"]
    );
    assert_eq!(
        result.checks,
        [
            "api::check.variant",
            "lib::check.variant",
            "ui::check.variant"
        ]
    );
    assert_eq!(
        result.scenarios,
        [
            "api::scenario.endpoints",
            "api::scenario.equal",
            "lib::scenario.endpoints",
            "lib::scenario.equal",
            "ui::scenario.endpoints",
            "ui::scenario.equal"
        ]
    );
    for alias in ["lib", "api", "ui"] {
        let record = &result.nodes[&action(alias)].node;
        assert_eq!(
            record.binding.as_ref().unwrap().sha256,
            Some(gdd::sha256(original.as_bytes()))
        );
        assert!(record.evidence.is_none());
    }
    assert_eq!(
        run(
            root,
            &["impact", "index", "--scope", "lib::action.match"],
            0
        ),
        serde_json::to_value(result).unwrap()
    );
    assert_eq!(git(&lib, &["show", "HEAD:service.rs"]), "replacement");
    assert_eq!(
        fs::read_to_string(app.join("ui/service.rs")).unwrap(),
        "dirty"
    );

    // Missing paths in the pin cannot be supplied by untracked files. Keep
    // the unaffected member from the same repository available for queries.
    fs::write(app.join("api/untracked.rs"), b"working tree only").unwrap();
    data["graphs"]["api"]["bindings"]["action.match"]["path"] = json!("api/untracked.rs");
    let partial = build(root, &data, "missing-file");
    assert_eq!(
        partial.index.graphs["api"].missing_files,
        ["api/untracked.rs"]
    );
    assert!(
        partial
            .index
            .gaps
            .iter()
            .any(|g| g.contains("api/untracked.rs"))
    );
    assert_eq!(partial.index.graphs["ui"].revision, app_commit);
    let response = run(
        root,
        &["query", "missing-file", "--scope", "api::action.match"],
        2,
    );
    assert_eq!(response["complete"], false);

    fs::copy(app.join("api/model.gdd.json"), app.join("api/other.json")).unwrap();
    data["graphs"]["api"]["model"] = json!("api/other.json");
    let partial = build(root, &data, "missing-model");
    assert!(!partial.index.graphs.contains_key("api"));
    assert!(
        partial
            .index
            .gaps
            .iter()
            .any(|g| g.contains("api/other.json"))
    );
    assert_eq!(partial.index.graphs["ui"].revision, app_commit);
}

#[test]
fn staged_guard_and_named_workspace_use_distinct_git_selections() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let named = root.join("named");
    let foreign = root.join("foreign");
    for (repo, bytes) in [(&named, "committed"), (&foreign, "other repository")] {
        fixture(repo);
        fs::write(repo.join("service.rs"), bytes).unwrap();
        write(
            repo.join("mapping.json"),
            &json!({
                "format":"gdd-code-alignment/0.1","project":"project.variant","source_id":"source.graphify",
                "bindings":[{"id":"code.match","targets":["action.match","component.variant"],
                    "selectors":[{"symbol":{"file":"service.rs","label":"matches()"}}]}],
                "relations":{"owned_by":"owned_by"}
            }),
        );
        git(repo, &["init", "-q"]);
        git(repo, &["add", "."]);
        git(repo, &["commit", "-qm", "Fixture"]);
    }
    let pin = git(&named, &["rev-parse", "HEAD"]);
    assert_ne!(pin, git(&foreign, &["rev-parse", "HEAD"]));
    write(
        named.join("policy.json"),
        &json!({
            "format":"gdd-guard/0.1","model":"model.gdd.json","scope":["action.match"],
            "graphify":{"root":".","mapping":"mapping.json","required":["edge.owner"]},
            "tests":[{"id":"test.behavior","argv":["git","--version"],"cwd":"."}],
            "protect":["service.rs"],"code_files":["service.rs"]
        }),
    );
    let install = command(&named, env!("CARGO_BIN_EXE_gdd"), None)
        .args(["guard", "install", "--policy", "policy.json"])
        .output()
        .unwrap();
    assert!(install.status.success(), "{install:?}");

    let hook = named.join(".git/hook-index");
    let hook_git = |args: &[&str]| git_index(&named, args, Some(&hook));
    let file = named.join("service.rs");
    fs::write(&file, "ordinary index").unwrap();
    git(&named, &["add", "service.rs"]);
    hook_git(&["read-tree", "HEAD"]);
    let hook_bytes = b"hook index\r\n\0\xff";
    fs::write(&file, hook_bytes).unwrap();
    hook_git(&["add", "service.rs"]);
    assert_eq!(
        hook_git(&["rev-parse", ":service.rs"]),
        git(&named, &["hash-object", "--no-filters", "service.rs"])
    );
    let hook_tree = hook_git(&["write-tree"]);
    assert_ne!(hook_tree, git(&named, &["write-tree"]));
    assert_ne!(hook_tree, git(&named, &["rev-parse", "HEAD^{tree}"]));
    let files = json!({"service.rs":gdd::sha256(hook_bytes)}).to_string();
    let expected_revision = format!("sha256:{}", gdd::sha256(files.as_bytes()));
    fs::write(&file, "working tree").unwrap();

    // The protected file must block the staged check before external tools run.
    let staged = command(&named, env!("CARGO_BIN_EXE_gdd"), Some(&hook))
        .args(["guard", "check", "--staged", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(staged.status.code(), Some(1), "{staged:?}");
    let report: Value = serde_json::from_slice(&staged.stdout).unwrap();
    assert_eq!(report["candidate"], json!({"tree":hook_tree,"commit":null}));
    assert_eq!(report["evidence_revision"], expected_revision);
    assert!(
        report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == "guard.protected" && c["result"] == "FAIL")
    );

    let mut data = registry(&["named"]);
    data["repositories"]["named"]["revision"] = json!("HEAD");
    write(root.join("workspace.json"), &data);
    let output = command(&root, env!("CARGO_BIN_EXE_gdd"), Some(&hook))
        .env("GIT_DIR", foreign.join(".git"))
        .env("GIT_WORK_TREE", &foreign)
        .args(["workspace", "build", "workspace.json", "--output", "index"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(summary["index"]["graphs"]["named"]["revision"], pin);
    let mut reader = Reader::open(
        root.join("index").to_str().unwrap(),
        summary["revision"].as_str(),
    )
    .unwrap();
    let id = action("named");
    let result =
        workspace::impact(&mut reader, std::slice::from_ref(&id), Options::default()).unwrap();
    assert!(result.complete);
    assert_eq!(
        result.nodes[&id].node.binding.as_ref().unwrap().sha256,
        Some(gdd::sha256(b"committed"))
    );
}

#[test]
fn matrix_oracle() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids = ["a", "b", "c"];
    for alias in ids {
        fixture(&root.join(alias));
    }
    let mut data = registry(&ids);
    for mask in 0..512u16 {
        let arc = |i: usize, j: usize| mask & (1 << (3 * i + j)) != 0;
        let mut reach = [[false; 3]; 3];
        let mut links = vec![];
        for i in 0..3 {
            for j in 0..3 {
                reach[i][j] = i == j || arc(i, j);
                if arc(i, j) {
                    links.push(link(ids[i], ids[j]));
                }
            }
        }
        // Warshall closure uses no production graph decisions or queue.
        for k in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    reach[i][j] |= reach[i][k] && reach[k][j];
                }
            }
        }
        data["links"] = Value::Array(links);
        let mut reader = build(root, &data, "index");
        for start in 0..3 {
            for reverse in [false, true] {
                let scope = [action(ids[start])];
                let slice = if reverse {
                    workspace::impact(&mut reader, &scope, Options::default())
                } else {
                    workspace::query(&mut reader, &scope, Options::default())
                }
                .unwrap();
                assert!(slice.complete, "{mask}");
                let expected: BTreeSet<_> = (0..3)
                    .filter(|&j| {
                        if reverse {
                            reach[j][start]
                        } else {
                            reach[start][j]
                        }
                    })
                    .map(|j| action(ids[j]))
                    .collect();
                let actual: BTreeSet<_> = slice
                    .nodes
                    .iter()
                    .filter(|(_, n)| n.node.kind == "action")
                    .map(|(id, _)| id.clone())
                    .collect();
                assert_eq!(actual, expected, "{mask}");
                for id in actual {
                    let path = slice.path(&id).unwrap();
                    assert_eq!(path[0], scope[0]);
                    assert_eq!(path.len(), slice.nodes[&id].distance + 1);
                    for pair in path.windows(2) {
                        let ix = |name: &str| ids.iter().position(|v| action(v) == name).unwrap();
                        let (i, j) = (ix(&pair[0]), ix(&pair[1]));
                        let (from, to) = if reverse { (j, i) } else { (i, j) };
                        assert!(arc(from, to));
                        let step = slice.nodes[&pair[1]].via.as_ref().unwrap();
                        assert_eq!(step.reverse, reverse);
                        assert_eq!(
                            step.edge,
                            format!("workspace/edge.{}.{}", ids[from], ids[to])
                        );
                    }
                }
            }
        }
        fs::remove_dir_all(root.join("index")).unwrap();
    }
}

#[test]
fn bounded_reads() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let names: Vec<_> = (0..300).map(|n| format!("repo{n}")).collect();
    let mut data = registry(&names.iter().map(String::as_str).collect::<Vec<_>>());
    for name in &names {
        fixture(&root.join(name));
    }
    data["links"] = Value::Array(names.windows(2).map(|p| link(&p[0], &p[1])).collect());
    let published = build(root, &data, "index");
    assert_eq!(published.index.graphs.len(), 300);
    assert!(published.index.gaps.is_empty());
    let dir = root.join("index");
    let path = dir.to_str().unwrap();
    let object = |hash: &str| dir.join(format!("objects/{hash}.json"));
    let first = object(&published.index.graphs["repo0"].catalog);
    let catalog: Value = serde_json::from_slice(&fs::read(first).unwrap()).unwrap();
    for name in &names {
        fs::remove_dir_all(root.join(name)).unwrap();
    }
    fs::remove_file(object(&published.index.graphs["repo2"].catalog)).unwrap();
    let scope = [action("repo0")];
    let mut reader = Reader::open(path, Some(&published.revision)).unwrap();
    assert_eq!(reader.loaded(), (0, 0));
    let found = reader.find("MATCHES", Some("repo0"), 1).unwrap();
    assert!(found.matches.contains_key(&scope[0]));
    assert_eq!(reader.loaded(), (1, 0));
    assert_eq!(
        run(
            root,
            &["find", "index", "service.rs", "--graph", "repo0"],
            0
        ),
        serde_json::to_value(found).unwrap()
    );
    assert_eq!(
        run(root, &["find", "index", "action.match", "--limit", "1"], 2)["truncated"],
        true
    );
    let slice = workspace::query(
        &mut reader,
        &scope,
        Options {
            depth: Some(1),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!slice.complete);
    assert_eq!(
        slice.frontier.keys().collect::<Vec<_>>(),
        ["repo2::action.match"]
    );
    assert_eq!(reader.loaded(), (2, 2));
    let capped = run(
        root,
        &["query", "index", "--scope", &scope[0], "--limit", "2"],
        2,
    );
    assert_eq!(capped, serde_json::to_value(slice).unwrap());
    let mut broken = capped;
    assert!(workspace::Slice::read(&serde_json::to_vec(&broken).unwrap()).is_ok());
    broken["nodes"][action("repo1")]["via"]["reverse"] = json!(true);
    assert!(workspace::Slice::read(&serde_json::to_vec(&broken).unwrap()).is_err());
    assert!(workspace::query(&mut reader, &scope, Options::default()).is_err());
    assert!(Reader::open(path, Some("incorrect")).is_err());
    assert!(Reader::open("https://example.invalid", None).is_err());
    fs::write(
        object(catalog["action.match"]["object"].as_str().unwrap()),
        b"{}",
    )
    .unwrap();
    let mut reader = Reader::open(path, None).unwrap();
    assert!(
        reader
            .node(&scope[0])
            .unwrap_err()
            .to_string()
            .contains("digest mismatch")
    );
}

#[test]
fn change_and_reuse() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let ids = ["client", "service", "other"];
    let mut data = registry(&ids);
    for name in ids {
        fixture(&root.join(name));
    }
    data["links"] = json!([link("client", "service")]);
    data["products"] = json!({"app":{"title":"Client","roots":[action("client")]}});
    let mut old = build(root, &data, "old");
    fs::write(root.join("service/service.rs"), "changed").unwrap();
    let mut new = build(root, &data, "new");
    let diff = workspace::compare(&mut old, &mut new, &[]).unwrap();
    for name in ["client", "service"] {
        let c = &diff.conclusions[&action(name)];
        assert_eq!(c.basis, "RECHECK");
        assert_eq!(c.changed_inputs, [action("service")]);
        assert_eq!(c.implementation, "UNKNOWN");
    }
    let other = &diff.conclusions[&action("other")];
    assert_eq!(other.basis, "UNCHANGED");
    assert_eq!(other.implementation, "UNKNOWN");
    data["links"] = json!([]);
    let mut removed = build(root, &data, "removed");
    let change = workspace::compare(&mut new, &mut removed, &[]).unwrap();
    assert_eq!(change.conclusions[&action("client")].basis, "RECHECK");
    assert_eq!(change.conclusions[&action("service")].basis, "UNCHANGED");
    data["links"] = json!([link("client", "service"), link("service", "missing")]);
    data["links"][0]["to_revision"] = json!("sha256:stale");
    data["links"][1]["basis"] = json!("observed");
    fs::remove_file(root.join("service/service.rs")).unwrap();
    let mut incomplete = build(root, &data, "incomplete");
    let query = run(
        root,
        &["query", "incomplete", "--scope", &action("client")],
        2,
    );
    let gaps = query["gaps"].to_string();
    for reason in [
        "Stale pin",
        "Missing code",
        "Unresolved endpoint",
        "awaits review",
    ] {
        assert!(gaps.contains(reason), "{gaps}");
    }
    assert!(query["frontier"].get(action("missing")).is_some());
    let change = workspace::compare(&mut old, &mut incomplete, &[action("client")]).unwrap();
    assert_eq!(change.conclusions[&action("client")].basis, "UNKNOWN");
}

#[test]
fn rejects_ambiguous_or_unsafe_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("ws.json");
    let output = root.join("index");
    let mut data = registry(&["a"]);
    for invalid in ["../other", "/a", "d/.git/hooks"] {
        data["graphs"]["a"]["model"] = json!(invalid);
        write(&path, &data);
        assert!(workspace::build(&path, &output, None).is_err());
    }
    fs::write(&path, r#"{"id":"a","id":"b"}"#).unwrap();
    assert!(workspace::build(&path, &output, None).is_err());
    assert!(!output.exists());
    fixture(&root.join("a"));
    data = registry(&["a"]);
    let first = build(root, &data, "index");
    assert_eq!(first.revision, build(root, &data, "repeat").revision);
    assert!(workspace::build(&root.join("workspace.json"), &output, None).is_err());
}
