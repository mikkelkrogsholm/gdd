//! Independent directed-graph oracle and end-to-end controls for package bans.

use gdd::code_check::{PackageCheckOptions, Reach, assess_declaration_ban, check_packages};
use gdd::observation::{
    Capture, Context, Coverage, Direction, Endpoint, Evidence, Fact, Input, PYTHON_PROFILE,
    Producer, RUST_PROFILE, Relation, Source,
};
use gdd::report::CheckResult::{self, Fail, Pass, Unknown};
use gdd::validation::{Profile, ValidationOptions, validate_path};
use gdd::{bundle, input, projection, rust_packages, workflow};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const A: &str = "component.a";
const B: &str = "component.b";
const C: &str = "component.c";
const MEMBERS: [(&str, &str); 3] = [("a", A), ("b", B), ("c", C)];

struct Graph<'a> {
    edges: &'a [(&'a str, &'a str)],
    bindings: BTreeMap<String, String>,
    capture: Capture,
    current: Context,
}

impl<'a> Graph<'a> {
    fn new(members: &[(&str, &str)], edges: &'a [(&'a str, &'a str)]) -> Self {
        let resource = |id: &str| format!("{id}/Cargo.toml");
        let current = Context {
            source: Source {
                id: "source.cargo".into(),
                producer: Producer::Rust,
                version: "cargo 1.94.0".into(),
                profile: RUST_PROFILE.into(),
            },
            implementation: "implementation.example".into(),
            source_root: "/workspace".into(),
            configuration_revision: gdd::canonical_digest(&json!(edges)),
            inventory: members
                .iter()
                .map(|(id, _)| Input::from_bytes(resource(id), id.as_bytes()))
                .collect(),
        };
        let revision = current.revision();
        let endpoints = members
            .iter()
            .map(|&(id, _)| Endpoint {
                id: id.into(),
                resource: resource(id),
                pointer: None,
            })
            .collect();
        let facts = edges
            .iter()
            .map(|&(from, to)| Fact {
                from: from.into(),
                to: to.into(),
                relation: Relation::DeclaresPackage,
                direction: Direction::SourceToTarget,
                direction_basis: Some("Declared dependency".into()),
                graphify: None,
                evidence: Evidence {
                    context_revision: revision.clone(),
                    resource: resource(from),
                    pointer: None,
                    line: None,
                    column: None,
                },
            })
            .collect();
        let coverage = Coverage {
            complete: true,
            limits: vec![],
        };
        Self {
            edges,
            bindings: members
                .iter()
                .map(|&(id, component)| (id.into(), component.into()))
                .collect(),
            capture: Capture::new(current.clone(), endpoints, facts, coverage).unwrap(),
            current,
        }
    }

    fn expect(&self, from: &str, to: &str, reach: Reach, expected: CheckResult) -> Vec<String> {
        let decision = assess_declaration_ban(
            &self.capture,
            &self.current,
            &self.bindings,
            from,
            to,
            reach,
        );
        let path = decision.witness;
        assert_eq!(
            decision.result, expected,
            "{from} → {to} {reach:?}, edges {:?}, path {path:?}",
            self.edges
        );
        if expected == Fail {
            assert!(path.len() >= 2, "A witness needs a positive number of hops");
            if reach == Reach::Direct {
                assert_eq!(path.len(), 2);
            }
            assert_eq!(self.bindings[&path[0]], from);
            assert_eq!(self.bindings[path.last().unwrap()], to);
            assert!(path.iter().all(|id| self.bindings.contains_key(id)));
            for hop in path.windows(2) {
                assert!(
                    self.edges.contains(&(hop[0].as_str(), hop[1].as_str())),
                    "{path:?} in {:?}",
                    self.edges
                );
            }
        } else {
            assert!(path.is_empty(), "Unexpected witness {path:?}");
        }
        path
    }
}

#[test]
fn all_direct_and_positive_length_transitive_bans_on_three_members() {
    let mut decisions = 0;
    for mask in 0..512 {
        let mut edges = Vec::new();
        let mut adjacent = [[false; 3]; 3];
        for (i, &(from, _)) in MEMBERS.iter().enumerate() {
            for (j, &(to, _)) in MEMBERS.iter().enumerate() {
                if mask & (1 << (3 * i + j)) != 0 {
                    adjacent[i][j] = true;
                    edges.push((from, to));
                }
            }
        }
        // Warshall closure starts without identity edges. A diagonal entry
        // must be backed by a self-loop or a positive-length return cycle.
        let mut closure = adjacent;
        for k in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    closure[i][j] |= closure[i][k] && closure[k][j];
                }
            }
        }
        let graph = Graph::new(&MEMBERS, &edges);
        for (i, &(_, from)) in MEMBERS.iter().enumerate() {
            for (j, &(_, to)) in MEMBERS.iter().enumerate() {
                for (reach, violates) in [
                    (Reach::Direct, adjacent[i][j]),
                    (Reach::Transitive, closure[i][j]),
                ] {
                    graph.expect(from, to, reach, if violates { Fail } else { Pass });
                    decisions += 1;
                }
            }
        }
    }
    assert_eq!(decisions, 9_216);
}

#[test]
fn sharing_a_component_never_joins_disconnected_packages() {
    let members = [("a", A), ("b1", B), ("b2", B), ("c", C)];
    let edges = [("a", "b1"), ("b2", "c"), ("b1", "b2")];
    let separate = Graph::new(&members, &edges[..2]);
    separate.expect(A, C, Reach::Transitive, Pass);
    separate.expect(B, B, Reach::Transitive, Pass);
    let joined = Graph::new(&members, &edges);
    assert_eq!(joined.expect(B, B, Reach::Direct, Fail), ["b1", "b2"]);
    assert_eq!(
        joined.expect(A, C, Reach::Transitive, Fail),
        ["a", "b1", "b2", "c"]
    );
    joined.expect(C, A, Reach::Transitive, Pass);
}

#[test]
fn unresolved_members_and_coverage_cannot_erase_an_independent_violation() {
    let members = [("a", A), ("b1", B), ("b2", B), ("c", C)];
    let mut graph = Graph::new(
        &members,
        &[("a", "b1"), ("b1", "c"), ("a", "b2"), ("b2", "c")],
    );
    graph.capture.coverage = Coverage {
        complete: false,
        limits: vec!["Unresolved dependency".into()],
    };
    graph.expect(C, A, Reach::Direct, Unknown);
    graph.bindings.remove("b1");
    assert_eq!(
        graph.expect(A, C, Reach::Transitive, Fail),
        ["a", "b2", "c"]
    );
    graph.capture.coverage.complete = true;
    graph.bindings.remove("b2");
    graph.expect(A, C, Reach::Transitive, Unknown);
    graph.expect(A, B, Reach::Direct, Unknown);
}

#[test]
fn stale_inventories_mixed_snapshots_and_imports_cannot_decide_a_declaration_ban() {
    let chain = || Graph::new(&MEMBERS, &[("a", "b"), ("b", "c")]);
    let mut stale = chain();
    stale.current.inventory[0].sha256 = gdd::sha256(b"changed");
    stale.expect(A, C, Reach::Transitive, Unknown);
    stale.expect(C, A, Reach::Transitive, Unknown);
    let mut mixed = chain();
    mixed.capture.facts[1].evidence.context_revision = stale.current.revision();
    mixed.expect(A, C, Reach::Transitive, Unknown);
    let mut wrong = chain();
    wrong.capture.facts[1].relation = Relation::Imports;
    wrong.expect(A, C, Reach::Transitive, Unknown);

    // Even an internally valid Python capture cannot support this query.
    wrong.current.source.producer = Producer::Python;
    wrong.current.source.profile = PYTHON_PROFILE.into();
    wrong.capture.context = wrong.current.clone();
    wrong.capture.context_revision = wrong.current.revision();
    for fact in &mut wrong.capture.facts {
        fact.relation = Relation::Imports;
        fact.evidence.context_revision = wrong.capture.context_revision.clone();
    }
    wrong.capture.validate_against(&wrong.current).unwrap();
    wrong.expect(A, C, Reach::Transitive, Unknown);
    wrong.expect(C, A, Reach::Transitive, Unknown);
}

const IMPLEMENTATION: &str = "implementation.gdd";
const RULE: &str = "rule.headless";

// Keep the reviewed policy and all five bindings. In this controlled
// workspace the only edges are viewer → conformance → core.
fn capture_workspace(root: &Path) -> Vec<u8> {
    let mut packages = vec![];
    let mut ids = vec![];
    for (name, dir, dependency) in [
        ("core", "", None),
        (
            "viewer",
            "crates/viewer",
            Some(("conformance", "crates/conformance", "../conformance")),
        ),
        (
            "conformance",
            "crates/conformance",
            Some(("core", "", "../..")),
        ),
        ("tutorial", "docs/tutorial/rust", None),
        ("concert", "examples/concert-app", None),
    ] {
        let package = root.join(dir);
        fs::create_dir_all(package.join("src")).unwrap();
        fs::write(package.join("src/lib.rs"), "").unwrap();
        let mut contents = format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n");
        if dir.is_empty() {
            contents.push_str("[workspace]\nmembers=['crates/viewer','crates/conformance','docs/tutorial/rust','examples/concert-app']\n");
        }
        let mut dependencies = vec![];
        if let Some((target, directory, relative)) = dependency {
            contents.push_str(&format!("[dependencies]\n{target}={{path='{relative}'}}\n"));
            let path = if directory.is_empty() {
                root.to_owned()
            } else {
                root.join(directory)
            };
            dependencies.push(json!({
                "name":target, "path":path, "kind":null, "source":null,
                "optional":false, "target":null, "rename":null,
            }));
        }
        let manifest = package.join("Cargo.toml");
        fs::write(&manifest, contents).unwrap();
        let id = format!("id-{name}");
        packages.push(json!({
            "id":id, "name":name, "source":null, "manifest_path":manifest, "dependencies":dependencies,
        }));
        ids.push(id);
    }
    fs::write(root.join("Cargo.lock"), "# Frozen test workspace\n").unwrap();
    let metadata = json!({
        "version":1, "resolve":null, "workspace_root":root, "workspace_members":ids, "packages":packages,
    });
    rust_packages::prepare(
        root,
        "cargo 1.94.0",
        &serde_json::to_vec(&metadata).unwrap(),
    )
    .unwrap()
}

struct Project {
    dir: TempDir,
    root: PathBuf,
    model: PathBuf,
    capture: Vec<u8>,
}

impl Project {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let source = Path::new("verification/architecture/layers");
        for file in ["gdd.json", "records.json", "boundary.json"] {
            fs::copy(source.join(file), dir.path().join(file)).unwrap();
        }
        let root = dir.path().join("workspace");
        let capture = capture_workspace(&root);
        let model = dir.path().join("gdd.json");
        Self {
            dir,
            root,
            model,
            capture,
        }
    }

    fn read(&self, file: &str) -> Value {
        serde_json::from_slice(&fs::read(self.dir.path().join(file)).unwrap()).unwrap()
    }

    fn write(&self, file: &str, value: &Value) {
        fs::write(
            self.dir.path().join(file),
            serde_json::to_vec(value).unwrap(),
        )
        .unwrap();
    }

    // Isolate each policy error by keeping the ledger current after a repin.
    fn install_model(&self, model: &Value) {
        self.write("gdd.json", model);
        let bundle = bundle::load_model_only(&self.model);
        let revision = &bundle.snapshot().unwrap().revision;
        let mut ledger = self.read("records.json");
        for record in ledger["records"].as_object_mut().unwrap().values_mut() {
            record["spec_revision"] = json!(revision);
        }
        self.write("records.json", &ledger);
    }

    fn install_policy(&self, policy: &Value) {
        self.install_bytes(&serde_json::to_vec(policy).unwrap());
    }

    fn install_bytes(&self, bytes: &[u8]) {
        fs::write(self.dir.path().join("boundary.json"), bytes).unwrap();
        let mut model = self.read("gdd.json");
        model["sources"]["source.policy"]["revision"]["sha256"] = json!(gdd::sha256(bytes));
        self.install_model(&model);
    }

    fn reverse(&self, reach: &str) {
        let mut policy = self.read("boundary.json");
        policy["from"] = json!("component.viewer");
        policy["to"] = json!("component.core");
        policy["reach"] = json!(reach);
        self.install_policy(&policy);
    }

    fn check(&self, scope: &[String]) -> Value {
        check_packages(
            &self.model,
            PackageCheckOptions {
                root: &self.root,
                implementation: IMPLEMENTATION,
                records: None,
                scope,
                capture: &self.capture,
            },
        )
        .unwrap()
    }

    fn result(&self, expected: &str) -> Value {
        let report = self.check(&[RULE.into()]);
        assert_eq!(report["result"], expected, "{report}");
        report
    }
}

#[test]
fn pinned_policy_preserves_projection_readiness_and_workflow_planning() {
    let project = Project::new();
    projection::load_projection_bundle(&project.model).unwrap();
    let options = ValidationOptions {
        profiles: &[Profile::Readiness],
        ..Default::default()
    };
    let readiness = validate_path(&project.model, options, None).unwrap();
    assert_eq!(readiness.exit_code(), 0, "{:?}", readiness.checks);
    let request = json!({
        "format":"gdd-work-request/0.1","id":"work.layers","objective":"Keep the core independent.",
        "implementation":IMPLEMENTATION,"base_code_revision":gdd::canonical_digest(&json!("base")),
        "packages":[{
            "id":"package.check","scope":["action.check"],"read_resources":["boundary.json"],
            "write_resources":["src/lib.rs"],"workspace":"worktrees/layers",
            "deliverables":["Keep the viewer optional."],"integration_plan":"Run check.headless."
        }],
        "serialized":[],"integration":{"owner":"actor.lead","checks":["check.headless"]},
    });
    let draft =
        workflow::prepare_workflow(&project.model, &input::Value::from(&request), None).unwrap();
    assert_eq!(draft.report.exit_code(), 0, "{:?}", draft.report.checks);
    let packet = &draft.artifact["packages"][0];
    let slice = &packet["model_slice"];
    assert_eq!(
        slice["nodes"][RULE]["source_refs"][0]["source"],
        "source.policy"
    );
    assert_eq!(
        slice["sources"]["source.policy"],
        project.read("gdd.json")["sources"]["source.policy"]
    );
    assert_eq!(
        packet["required_checks"][0]["checks"],
        json!(["check.headless"])
    );
}

#[test]
fn selected_policy_reports_continuous_source_witnesses_and_raw_capture_identity() {
    let project = Project::new();
    let clean = project.result("PASS");
    assert_eq!(clean["profile"], RUST_PROFILE);
    assert!(clean.get("runtime").is_none());
    assert_eq!(
        clean["capture_revision"],
        format!("sha256:{}", gdd::sha256(&project.capture))
    );
    project.reverse("direct");
    project.result("PASS");
    project.reverse("transitive");
    let report = project.result("FAIL");
    assert_eq!(report["scope"], json!([RULE]));
    let check = &report["checks"][0];
    let policy = fs::read(project.dir.path().join("boundary.json")).unwrap();
    assert_eq!(
        check["policy_revision"],
        format!("sha256:{}", gdd::sha256(&policy))
    );
    assert_eq!(check["scope"], json!([RULE]));
    assert_eq!(check["result"], "FAIL");
    assert_eq!(check["from"], "component.viewer");
    assert_eq!(check["to"], "component.core");
    let path = check["path"].as_array().unwrap();
    assert_eq!(path.len(), 2);
    for (fact, (from, to, manifest)) in path.iter().zip([
        ("id-viewer", "id-conformance", "crates/viewer/Cargo.toml"),
        ("id-conformance", "id-core", "crates/conformance/Cargo.toml"),
    ]) {
        assert_eq!(fact["from"], from);
        assert_eq!(fact["to"], to);
        assert_eq!(fact["relation"], "declares_package");
        assert_eq!(fact["direction"], "source_to_target");
        assert_eq!(fact["evidence"]["resource"], manifest);
        assert_eq!(
            fact["evidence"]["context_revision"],
            report["declarations"]["capture"]["context_revision"]
        );
    }
    let mixed = project.check(&["rule.absent".into(), RULE.into()]);
    assert_eq!(mixed["result"], "FAIL");
    let checks = mixed["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2);
    let by_rule = |rule: &str| checks.iter().find(|c| c["scope"] == json!([rule])).unwrap();
    assert_eq!(by_rule("rule.absent")["result"], "UNKNOWN");
    assert_eq!(by_rule(RULE)["result"], "FAIL");
    assert_eq!(by_rule(RULE)["path"], check["path"]);

    fs::write(project.root.join("Cargo.lock"), "drift").unwrap();
    project.result("UNKNOWN");
}

#[test]
fn wrong_scope_and_rejected_companion_fields_never_clear_the_rule() {
    let project = Project::new();
    assert_eq!(project.check(&[])["result"], "UNKNOWN");
    for scope in ["rule.other", "action.check"] {
        assert_eq!(
            project.check(&[scope.into()])["result"],
            "UNKNOWN",
            "{scope}"
        );
    }
    let original = project.read("boundary.json");
    for (field, invalid) in [
        ("project_id", "project.other"),
        ("rule_id", "rule.other"),
        ("format", "gdd-package-policy/0.2"),
        ("profile", PYTHON_PROFILE),
        ("relation", "imports"),
        ("reach", "indirect"),
        ("policy", "allow"),
        ("from", "component.absent"),
        ("to", "action.check"),
        ("unrecognized", "extra"),
    ] {
        let mut policy = original.clone();
        policy[field] = json!(invalid);
        project.install_policy(&policy);
        assert_eq!(
            project.check(&[RULE.into()])["result"],
            "UNKNOWN",
            "{field}"
        );
    }
    let duplicate = format!(r#"{{"reach":"direct",{}"#, &original.to_string()[1..]);
    project.install_bytes(duplicate.as_bytes());
    project.result("UNKNOWN");
    let mut omitted = original;
    omitted.as_object_mut().unwrap().remove("reach");
    project.install_policy(&omitted);
    project.result("UNKNOWN");
}

#[test]
fn policy_selection_requires_one_current_pin_and_no_inline_constraint() {
    let project = Project::new();
    let path = project.dir.path().join("boundary.json");
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    project.result("UNKNOWN");
    fs::write(&path, [bytes.as_slice(), b"\n"].concat()).unwrap();
    project.result("UNKNOWN");
    fs::write(&path, &bytes).unwrap();
    project.result("PASS");

    let original = project.read("gdd.json");
    for (field, invalid) in [
        ("/rule/blocking", json!(false)),
        ("/rule/category", json!("invariant")),
        ("/source_refs/0/purpose", json!("provenance")),
        (
            "/source_refs/0/selector",
            json!({"kind":"json-pointer","value":"/from"}),
        ),
    ] {
        let mut model = original.clone();
        *model["nodes"][RULE].pointer_mut(field).unwrap() = invalid;
        project.install_model(&model);
        assert_eq!(
            project.check(&[RULE.into()])["result"],
            "UNKNOWN",
            "{field}"
        );
    }

    let mut duplicate = original.clone();
    fs::write(project.dir.path().join("second.json"), bytes).unwrap();
    duplicate["sources"]["source.second"] = original["sources"]["source.policy"].clone();
    duplicate["sources"]["source.second"]["uri"] = json!("second.json");
    duplicate["nodes"][RULE]["source_refs"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "source":"source.second","purpose":"contract","selector":{"kind":"whole-document"}
        }));
    project.install_model(&duplicate);
    project.result("UNKNOWN");

    project.install_model(&original);
    project.result("PASS");
    let mut inline = original;
    inline["nodes"][RULE]["rule"]["constraint"] = json!({
        "relation":"declares_package","policy":"forbid","reach":"transitive",
        "from":"component.core","to":"component.viewer"
    });
    project.write("gdd.json", &inline);
    assert!(projection::load_projection_bundle(&project.model).is_err());
    project.result("UNKNOWN");
}

#[test]
fn intermediate_bindings_must_be_current_literal_and_unambiguous() {
    let project = Project::new();
    project.reverse("transitive");
    let original = project.read("records.json");
    let mut missing = original.clone();
    missing["records"]
        .as_object_mut()
        .unwrap()
        .remove("binding.conformance");
    project.write("records.json", &missing);
    project.result("UNKNOWN");
    let mut conflict = original.clone();
    conflict["records"]["binding.other"] = original["records"]["binding.conformance"].clone();
    conflict["records"]["binding.other"]["targets"] = json!(["component.core"]);
    project.write("records.json", &conflict);
    project.result("UNKNOWN");
    for (key, value) in [
        (
            "spec_revision",
            json!(gdd::canonical_digest(&json!("historical"))),
        ),
        ("resource", json!("crates/*/Cargo.toml")),
        ("selector", json!({"kind":"line-range","value":"1-3"})),
        ("implementation", json!("implementation.other")),
    ] {
        let mut ledger = original.clone();
        ledger["records"]["binding.conformance"][key] = value;
        project.write("records.json", &ledger);
        assert_eq!(project.check(&[RULE.into()])["result"], "UNKNOWN", "{key}");
    }
    let mut independent = original;
    independent["records"]
        .as_object_mut()
        .unwrap()
        .remove("binding.tutorial");
    project.write("records.json", &independent);
    project.result("FAIL");
}

#[test]
fn binding_revision_tracks_reviewed_mapping_and_record_changes_only() {
    let project = Project::new();
    let initial = project.result("PASS");
    assert!(
        initial["binding_revision"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    let mut ledger = project.read("records.json");
    let plan = &ledger["records"]["check.headless"];
    ledger["records"]["evidence.pending"] = json!({
        "kind":"evidence","check":"check.headless","check_revision":gdd::canonical_digest(plan),
        "implementation":IMPLEMENTATION,"spec_revision":plan["spec_revision"],"code_revision":null,
        "scope":plan["scope"],"checker":{"name":"rust-tests","version":"fixture"},
        "result":"UNKNOWN","executed":false,"reason":"Host tests pending.",
        "environment":{},"evidence_uri":"fixtures/pending"
    });
    project.write("records.json", &ledger);
    assert_eq!(
        project.result("PASS")["binding_revision"],
        initial["binding_revision"]
    );

    ledger["records"]["binding.tutorial"]["targets"] = json!(["component.viewer"]);
    project.write("records.json", &ledger);
    let changed = project.result("PASS");
    assert_eq!(changed["spec_revision"], initial["spec_revision"]);
    assert_eq!(changed["capture_revision"], initial["capture_revision"]);
    assert_ne!(changed["binding_revision"], initial["binding_revision"]);

    let envelope: Value = serde_json::from_slice(&project.capture).unwrap();
    let inventory = &envelope["inventory"];
    let viewer = &mut ledger["records"]["binding.viewer"];
    viewer["status"] = json!("observed");
    viewer["code_revision"] = json!(gdd::canonical_digest(inventory));
    viewer["revision"] = json!(format!(
        "sha256:{}",
        inventory["crates/viewer/Cargo.toml"].as_str().unwrap()
    ));
    project.write("records.json", &ledger);
    assert_ne!(
        project.result("PASS")["binding_revision"],
        changed["binding_revision"]
    );
    ledger["records"]["binding.viewer"]["revision"] = json!(gdd::canonical_digest(&json!("stale")));
    project.write("records.json", &ledger);
    project.result("UNKNOWN");
}
