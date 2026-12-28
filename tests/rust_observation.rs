use gdd::observation::{Capture, CaptureError, Context, Direction, Input, read};
use gdd::report::CheckResult;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../schemas/architecture-observation.schema.json");
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

// Literal policy, manifest bindings and dependency direction from the reviewed example.
fn declarations() -> Value {
    let context = json!({
        "source": {
            "id": "source.metadata", "producer": "rust", "version": "1.96.0",
            "profile": "rust-package-declarations/0.1"
        },
        "implementation": "implementation.price",
        "source_root": "workspace.price",
        "configuration_revision": format!("sha256:{EMPTY}"),
        "inventory": [
            {"resource": "domain/Cargo.toml", "sha256": ABC},
            {"resource": "metadata.json", "sha256": ABC},
            {"resource": "ui/Cargo.toml", "sha256": EMPTY}
        ]
    });
    // Computed independently with Python hashlib over sorted, compact JSON.
    let context_revision =
        "sha256:e25a4bb5ef56f395e2506f7daaf2a3f6c48d5b323d5533a9fcba2956b8771f31";
    json!({
        "format": "gdd-architecture-observation/0.1",
        "context": context,
        "context_revision": context_revision,
        "endpoints": [
            {"id": "path+file:///price/domain#0.1.0", "resource": "domain/Cargo.toml", "pointer": null},
            {"id": "path+file:///price/ui#0.1.0", "resource": "ui/Cargo.toml", "pointer": null}
        ],
        "facts": [{
            "from": "path+file:///price/domain#0.1.0", "to": "path+file:///price/ui#0.1.0",
            "relation": "declares_package", "direction": "source_to_target",
            "direction_basis": "Cargo metadata format 1 dependency declaration", "graphify": null,
            "evidence": {"context_revision": context_revision, "resource": "metadata.json",
                         "pointer": "/packages/0/dependencies/0", "line": null, "column": null}
        }],
        "coverage": {"complete": true, "limits": ["normal unconditional non-optional workspace path dependencies"]}
    })
}

fn validator(schema: &str) -> jsonschema::Validator {
    gdd::validation::build_schema(&serde_json::from_str(schema).unwrap()).unwrap()
}

fn check_schema(schema: &str, value: &Value) {
    validator(schema).validate(value).unwrap();
}

#[test]
fn literal_declaration_round_trips_with_reviewed_binding_inputs() {
    let literal = declarations();
    check_schema(SCHEMA, &literal);
    let mut current: Context = serde_json::from_value(literal["context"].clone()).unwrap();
    current.inventory[0] = Input::from_bytes("domain/Cargo.toml", b"abc");
    current.inventory[2] = Input::from_bytes("ui/Cargo.toml", b"");
    current.inventory.reverse();
    let capture = read(&serde_json::to_vec(&literal).unwrap(), &current).unwrap();
    assert_eq!(serde_json::to_value(&capture).unwrap(), literal);

    let policy = json!({
        "format": "gdd-package-policy/0.1", "project_id": "project.price",
        "rule_id": "rule.no_ui", "profile": "rust-package-declarations/0.1",
        "relation": "declares_package", "policy": "forbid", "reach": "direct",
        "from": "component.domain", "to": "component.ui"
    });
    let bindings = [
        ("domain/Cargo.toml", "whole-document", "component.domain"),
        ("ui/Cargo.toml", "whole-document", "component.ui"),
    ];
    assert_eq!(literal["context"]["source"]["profile"], policy["profile"]);
    assert_eq!(literal["facts"][0]["relation"], policy["relation"]);
    for (side, (manifest, selector, component)) in ["from", "to"].into_iter().zip(bindings) {
        let id = literal["facts"][0][side].as_str().unwrap();
        let endpoint = capture
            .endpoints
            .iter()
            .find(|endpoint| endpoint.id == id)
            .unwrap();
        assert_eq!(endpoint.resource, manifest);
        assert_eq!(endpoint.pointer, None, "{selector}");
        assert_eq!(policy[side], component);
    }
}

#[test]
fn constructor_sorts_and_identity_covers_direction_locations_and_coverage() {
    let mut capture: Capture = serde_json::from_value(declarations()).unwrap();
    let mut second = capture.facts[0].clone();
    second.evidence.pointer = Some("/packages/0/dependencies/1".into());
    capture.facts.push(second);
    capture
        .coverage
        .limits
        .push("workspace members only".into());
    let identity = capture.identity().unwrap();
    capture.endpoints.reverse();
    capture.facts.reverse();
    capture.context.inventory.reverse();
    capture.coverage.limits.reverse();
    assert_eq!(capture.validate(), Err(CaptureError::Order));
    let mut rebuilt = Capture::new(
        capture.context,
        capture.endpoints,
        capture.facts,
        capture.coverage,
    )
    .unwrap();
    assert_eq!(rebuilt.identity().unwrap(), identity);
    rebuilt.facts[1].evidence.pointer = Some("/packages/0/dependencies/2".into());
    let evidence_changed = rebuilt.identity().unwrap();
    assert_ne!(evidence_changed, identity);
    let fact = rebuilt.facts.pop().unwrap();
    let mut reversed = fact.clone();
    reversed.from = fact.to;
    reversed.to = fact.from;
    rebuilt.facts.push(reversed);
    let direction_changed = rebuilt.identity().unwrap();
    assert_ne!(direction_changed, evidence_changed);
    rebuilt.coverage.complete = false;
    assert_ne!(rebuilt.identity().unwrap(), direction_changed);
}

#[test]
fn rejects_stale_mixed_and_malformed_inputs() {
    let literal = declarations();
    let capture: Capture = serde_json::from_value(literal.clone()).unwrap();
    let mut current = capture.context.clone();
    current.inventory[0] = Input::from_bytes("domain/Cargo.toml", b"edited during capture");
    assert_eq!(
        capture.validate_against(&current),
        Err(CaptureError::ContextMismatch)
    );
    let mut mixed = capture.clone();
    mixed.context = current;
    assert_eq!(mixed.validate(), Err(CaptureError::ContextMismatch));
    mixed.context_revision = mixed.context.revision();
    assert_eq!(mixed.validate(), Err(CaptureError::Evidence));
    let mut current = capture.context.clone();
    current.source.profile = "rust-package-declarations/0.2".into();
    assert_eq!(
        capture.validate_against(&current),
        Err(CaptureError::ContextMismatch)
    );
    let mut current = capture.context.clone();
    current.configuration_revision = format!("sha256:{ABC}");
    assert_eq!(
        capture.validate_against(&current),
        Err(CaptureError::ContextMismatch)
    );
    let mut foreign = capture.context.clone();
    foreign.source.id = "source.foreign".into();
    let mut forged = capture.clone();
    forged.facts[0].evidence.context_revision = foreign.revision();
    assert_eq!(forged.validate(), Err(CaptureError::Evidence));

    let mut duplicate = capture.clone();
    duplicate.endpoints[1].id = duplicate.endpoints[0].id.clone();
    assert_eq!(duplicate.validate(), Err(CaptureError::DuplicateEndpoint));
    let mut alias = capture.clone();
    alias.endpoints[1].resource = alias.endpoints[0].resource.clone();
    assert_eq!(alias.validate(), Err(CaptureError::DuplicateEndpoint));
    let mut missing = capture.clone();
    missing.endpoints.pop();
    assert_eq!(missing.validate(), Err(CaptureError::Endpoint));
    let mut unsupported = capture.clone();
    unsupported.coverage.complete = false;
    unsupported.coverage.limits.clear();
    assert_eq!(unsupported.validate(), Err(CaptureError::Coverage));

    let schema = validator(SCHEMA);
    let mut unknown = literal.clone();
    unknown["facts"][0]["relation"] = json!("calls");
    assert!(!schema.is_valid(&unknown));
    assert!(serde_json::from_value::<Capture>(unknown).is_err());
    let mut executable = literal;
    executable["facts"][0]["evidence"]["command"] = json!(["cargo", "metadata"]);
    assert!(!schema.is_valid(&executable));
    assert!(serde_json::from_value::<Capture>(executable).is_err());
}

#[test]
fn endpoint_and_witness_locations_must_resolve_inside_one_inventory() {
    let original: Capture = serde_json::from_value(declarations()).unwrap();
    let mut observation = original.clone();
    observation.endpoints[0].resource = "other/Cargo.toml".into();
    assert_eq!(observation.validate(), Err(CaptureError::Endpoint));
    for (field, invalid) in [
        ("resource", json!("foreign.json")),
        ("resource", json!("../metadata.json")),
        ("pointer", json!("/packages/~other/0")),
        ("line", json!(0)),
        ("column", json!(2)),
    ] {
        let mut value = declarations();
        value["facts"][0]["evidence"][field] = invalid;
        let capture: Capture = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(capture.validate(), Err(CaptureError::Evidence));
        assert_eq!(
            read(&serde_json::to_vec(&value).unwrap(), &original.context)
                .unwrap_err()
                .result(),
            CheckResult::Unknown
        );
    }
    let mut repeated = original.context.clone();
    repeated.inventory.push(repeated.inventory[0].clone());
    assert_eq!(
        Capture::new(repeated, vec![], vec![], original.coverage),
        Err(CaptureError::Inventory)
    );
}

#[test]
fn read_discards_stale_absence_and_isolates_uncertainty() {
    let mut literal = declarations();
    literal["facts"] = json!([]);
    let current: Context = serde_json::from_value(literal["context"].clone()).unwrap();
    let bytes = serde_json::to_vec(&literal).unwrap();
    let original = read(&bytes, &current).unwrap();
    let mut changed = current.clone();
    changed.inventory[0] = Input::from_bytes("domain/Cargo.toml", b"edited");
    let mut profile = current.clone();
    profile.source.profile = "rust-package-declarations/0.2".into();
    let mut foreign = current.clone();
    foreign.source.id = "source.other".into();
    let mut implementation = current.clone();
    implementation.implementation = "implementation.other".into();
    let mut config = current.clone();
    config.configuration_revision = format!("sha256:{ABC}");
    for other in [&changed, &profile, &foreign, &implementation, &config] {
        let error = read(&bytes, other).unwrap_err();
        assert_eq!(error.result(), CheckResult::Unknown);
        assert_eq!(error, CaptureError::ContextMismatch);
        assert_eq!(read(&bytes, &current).unwrap(), original);
    }
    literal["context"] = json!(changed);
    assert_eq!(
        read(&serde_json::to_vec(&literal).unwrap(), &changed),
        Err(CaptureError::ContextMismatch)
    );
    let mut empty = current;
    empty.inventory.clear();
    assert_eq!(
        Capture::new(empty, vec![], vec![], original.coverage),
        Err(CaptureError::Inventory)
    );
}

#[test]
fn reader_rejects_malformed_claims_and_never_executes_a_helper() {
    let scratch = tempfile::tempdir().unwrap();
    let sentinel = scratch.path().join("started");
    let helper = scratch.path().join("producer");
    std::fs::write(
        &helper,
        format!("#!/bin/sh\ntouch '{}'\n", sentinel.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let literal = declarations();
    let context: Context = serde_json::from_value(literal["context"].clone()).unwrap();
    for (field, value) in [
        ("command", json!([helper])),
        ("verifier", json!(helper)),
        ("receipt", json!({"result":"PASS"})),
    ] {
        let mut inserted = literal.clone();
        inserted[field] = value;
        let error = read(&serde_json::to_vec(&inserted).unwrap(), &context).unwrap_err();
        assert_eq!(error.result(), CheckResult::Unknown);
    }
    let mut unknown = literal.clone();
    unknown["facts"][0]["relation"] = json!("calls");
    assert_eq!(
        read(&serde_json::to_vec(&unknown).unwrap(), &context)
            .unwrap_err()
            .result(),
        CheckResult::Unknown
    );
    let repeated = literal
        .to_string()
        .replacen('{', r#"{"format":"foreign","#, 1);
    assert!(read(repeated.as_bytes(), &context).is_err());
    let mut inert = read(&serde_json::to_vec(&literal).unwrap(), &context).unwrap();
    inert.facts[0].direction_basis = Some(helper.display().to_string());
    assert_eq!(
        read(&serde_json::to_vec(&inert).unwrap(), &context).unwrap(),
        inert
    );
    assert!(!sentinel.exists());
}

#[test]
fn import_fact_and_legacy_python_report_keep_their_own_shapes() {
    let mut literal = declarations();
    literal["context"]["source"] = json!({
        "id": "source.python", "producer": "python", "version": "2.5.0", "profile": "python-imports/0.1"
    });
    literal["context"]["inventory"] = json!([
        {"resource": "domain.py", "sha256": ABC}, {"resource": "ui.py", "sha256": EMPTY}
    ]);
    literal["endpoints"] = json!([
        {"id": "domain", "resource": "domain.py"}, {"id": "ui", "resource": "ui.py"}
    ]);
    let context: Context = serde_json::from_value(literal["context"].clone()).unwrap();
    literal["context_revision"] = json!(context.revision());
    literal["facts"] = json!([{
        "from": "domain", "to": "ui", "relation": "imports", "direction": "source_to_target",
        "direction_basis": "static import", "evidence": {
            "context_revision": context.revision(), "resource": "domain.py", "line": 1, "column": 0
        }
    }]);
    literal["coverage"] =
        json!({"complete": true, "limits": ["statically resolved local imports"]});
    check_schema(SCHEMA, &literal);
    let capture: Capture = serde_json::from_value(literal).unwrap();
    capture.validate_against(&context).unwrap();
    let mut wrong_relation = capture.clone();
    wrong_relation.facts[0].relation = gdd::observation::Relation::DeclaresPackage;
    assert_eq!(wrong_relation.validate(), Err(CaptureError::Relation));

    let location = json!({"source_file": "domain.py", "line": 1, "column": 0,
                          "module": "ui", "target_file": "ui.py", "statement": "import ui"});
    let mut import = location.clone();
    import["imported"] = Value::Null;
    import["external"] = json!(false);
    let mut edge = location;
    edge["from"] = json!("component.domain");
    edge["to"] = json!("component.ui");
    let report = json!({
        "format": "gdd-code-observation/0.1", "tool": {"name": "gdd", "version": "2.5.0"},
        "runtime": {"implementation": "CPython", "python": "3.11.15"},
        "profile": "python-imports/0.1", "implementation": "implementation.price",
        "spec_revision": null, "code_revision": null, "scope": [], "source_root": "/price",
        "exclude": [], "ignored_directories": [], "omitted": [], "files": {"domain.py": ABC, "ui.py": EMPTY},
        "bindings": {}, "imports": [import], "edges": [edge], "constraints": [], "checks": [],
        "result": "UNKNOWN", "advisory": [], "notice": "Static source dependencies."
    });
    check_schema(
        include_str!("../schemas/code-observation.schema.json"),
        &report,
    );
    assert!(serde_json::from_value::<Capture>(report).is_err());
}

#[test]
fn graphify_keeps_mapping_confidence_and_direction_basis() {
    let raw = br#"{"directed":true,"graph":{"schema_version":1},"multigraph":false,
       "nodes":[{"id":"domain","file_type":"code","source_file":"domain.rs"},
                {"id":"ui","file_type":"code","source_file":"ui.rs"}],
       "links":[{"source":"domain","target":"ui","relation":"depends","confidence":"INFERRED"}]}"#;
    let (observed, report) = gdd::graphify::observe_graphify(
        raw,
        gdd::graphify::GraphifyOptions {
            profile: Some("graphify-node-link-v1"),
            producer_version: Some("0.9.75"),
            source_id: "source.graphify",
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.exit_code(), 0, "{}", json!(report));
    check_schema(
        include_str!("../schemas/observations.schema.json"),
        &observed,
    );
    assert_eq!(observed["format"], "gdd-observations/0.2");
    assert!(serde_json::from_value::<Capture>(observed.clone()).is_err());
    let mut context: Context = serde_json::from_value(declarations()["context"].clone()).unwrap();
    context.source = serde_json::from_value(json!({
        "id": observed["source_id"], "producer": "graphify",
        "version": observed["input_claims"]["producer_version"], "profile": observed["importer"]["profile"]
    })).unwrap();
    context.inventory = vec![Input::from_bytes("graphify.raw.json", raw)];
    let endpoints = observed["nodes"].as_array().unwrap().iter().map(|node| {
        serde_json::from_value(json!({
            "id": node["id"], "resource": "graphify.raw.json", "pointer": node["identity"]["pointer"]
        })).unwrap()
    }).collect();
    let edge = &observed["edges"][0];
    let fact = serde_json::from_value(json!({
        "from": edge["source_observation"], "to": edge["target_observation"],
        "relation": "mapped_graphify", "direction": edge["direction"]["value"], "direction_basis": edge["direction"]["basis"],
        "graphify": {"producer_relation": edge["raw"]["relation"], "mapped_relation": "uses", "confidence": edge["raw"]["confidence"]},
        "evidence": {"context_revision": context.revision(), "resource": "graphify.raw.json", "pointer": edge["identity"]["pointer"]}
    })).unwrap();
    let mut capture = Capture::new(
        context.clone(),
        endpoints,
        vec![fact],
        gdd::observation::Coverage {
            complete: true,
            limits: vec!["reviewed mapping scope".into()],
        },
    )
    .unwrap();
    let wire = serde_json::to_value(&capture).unwrap();
    assert_eq!(
        read(&serde_json::to_vec(&wire).unwrap(), &context).unwrap(),
        capture
    );
    assert_eq!(wire["facts"][0]["graphify"]["confidence"], "INFERRED");
    assert_eq!(wire["facts"][0]["direction_basis"], "/directed");
    assert_eq!(wire["facts"][0]["evidence"]["pointer"], "/links/0");
    capture.facts[0].direction = Direction::Unknown;
    capture.facts[0].direction_basis = None;
    assert_eq!(capture.validate(), Err(CaptureError::Direction));
    capture.coverage.complete = false;
    capture.coverage.limits = vec!["producer direction unknown".into()];
    for profile in [
        "graphify-0.9.75-ast",
        "graphify-0.9.75-node-link",
        "graphify-node-link-v1",
    ] {
        capture.context.source.profile = profile.into();
        capture.context_revision = capture.context.revision();
        capture.facts[0]
            .evidence
            .context_revision
            .clone_from(&capture.context_revision);
        read(&serde_json::to_vec(&capture).unwrap(), &capture.context).unwrap();
    }
}

#[test]
fn shared_ban_table_preserves_only_current_witnesses() {
    use CheckResult::{Fail, Pass, Unknown};
    use gdd::observation::BanCoverage::*;
    for (state, absent, present) in [
        (Unusable, Unknown, Unknown),
        (Partial, Unknown, Fail),
        (Complete, Pass, Fail),
    ] {
        assert_eq!(state.decide(false), absent);
        assert_eq!(state.decide(true), present);
    }
}
