use gdd::graphify::{
    AST_PROFILE, GraphifyOptions, NODE_LINK_PROFILE, SCHEMA_V1_PROFILE,
    alignment::{align, align_with_previous, reviewed_observations},
    import_graphify,
};
use gdd::observation::{self, Context, Direction, Input, Producer, Relation, Source};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn model() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/refinement.gdd.yaml")
}

fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn capture(dir: &Path, name: &str, input: &Value, profile: &str) -> PathBuf {
    let path = dir.join(format!("{name}.json"));
    let output = dir.join(name);
    write(&path, input);
    let opts = GraphifyOptions {
        profile: Some(profile),
        ..Default::default()
    };
    let report = import_graphify(&path, &output, opts).unwrap();
    assert_ne!(report.exit_code(), 1, "{report:?}");
    output
}

fn source() -> Value {
    serde_json::from_str(include_str!("../examples/graphify/raw.ast.json")).unwrap()
}

fn context(bundle: &Path, profile: &str) -> Context {
    let raw = fs::read(bundle.join("graphify.raw.json")).unwrap();
    Context {
        source: Source {
            id: "source.graphify".into(),
            producer: Producer::Graphify,
            version: "0.9.75".into(),
            profile: profile.into(),
        },
        implementation: "implementation.reservation".into(),
        source_root: "reservation".into(),
        configuration_revision: gdd::canonical_digest(&json!({"profile": profile})),
        inventory: vec![Input::from_bytes("graphify.raw.json", &raw)],
    }
}

fn mapping() -> Value {
    json!({
        "format":"gdd-code-alignment/0.1",
        "project":"example.refinement", "source_id":"source.graphify",
        "bindings":[
            {"id":"site.module","targets":["component.checkout","action.checkout"],"selectors":[{"producer_id":"reservation_py"}]},
            {"id":"site.entry","targets":["action.charge"],"selectors":[{"producer_id":"reservation_reserve"}]},
            {"id":"site.storage","targets":["action.record"],"selectors":[
                {"symbol":{"file":"reservation.py","label":"Reservation"}},
                {"symbol":{"file":"store.py","label":"StoredReservation"}}
            ]},
            {"id":"site.next","targets":["action.record"],"selectors":[{"producer_id":"target_after_migration"}]}
        ],
        "relations":{"calls":"calls","references":"depends_on"}
    })
}

#[test]
fn matches_shared_and_distributed_code_and_reports_a_move_and_a_removed_dependency() {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("align.json");
    write(&map, &mapping());
    let mut raw = source();
    let before = capture(dir.path(), "before", &raw, AST_PROFILE);
    raw["nodes"][1]["label"] = json!("StoredReservation");
    raw["nodes"][1]["source_file"] = json!("store.py");
    raw["nodes"].as_array_mut().unwrap().reverse();
    raw["edges"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e["relation"] != "calls");
    let after = capture(dir.path(), "after", &raw, AST_PROFILE);
    let report = align_with_previous(&model(), &after, &map, Some(&before)).unwrap();
    let current = &report["current"];
    assert_ne!(
        current["observation_revision"],
        report["changes"]["previous_observation_revision"]
    );
    assert_eq!(
        current["ideal_nodes"]["action.checkout"]["state"],
        "observed"
    );
    assert_eq!(
        current["ideal_nodes"]["component.checkout"]["state"],
        "observed"
    );
    assert_eq!(
        current["ideal_nodes"]["action.record"]["state"],
        "partially_observed"
    );
    assert_eq!(
        current["ideal_nodes"]["entity.receipt"]["state"],
        "unmapped"
    );
    assert_eq!(current["bindings"]["site.storage"]["state"], "matched");
    assert_eq!(current["bindings"]["site.next"]["state"], "unobserved");
    assert_eq!(
        current["comparable_ideal_edges"]["edge.charge.calls_record"],
        json!([])
    );
    assert_eq!(
        current["comparable_ideal_edges"]["edge.charge.depends_record"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(current["observed_edges"].as_array().unwrap().len(), 4);
    let changes = &report["changes"]["bindings"];
    assert_eq!(changes.as_object().unwrap().len(), 1);
    assert_eq!(
        changes["site.storage"]["before"][0]["file"],
        "reservation.py"
    );
    assert_eq!(changes["site.storage"]["after"][0]["file"], "store.py");
    assert_eq!(
        report["changes"]["dependencies"],
        json!([{
            "dependency":{"from_bindings":["site.entry"],"relation":"calls","to_bindings":["site.storage"]},
            "before":1,"after":0
        }])
    );
}

#[test]
fn ambiguous_matches_and_unknown_edge_directions_remain_unresolved() {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("map.json");
    let mut plan = mapping();
    plan["bindings"][2]["selectors"][1] = json!({"producer_id":"reservation_py"});
    write(&map, &plan);
    let raw: Value =
        serde_json::from_str(include_str!("../examples/graphify/export.undirected.json")).unwrap();
    let bundle = capture(dir.path(), "old", &raw, NODE_LINK_PROFILE);
    let report = align(&model(), &bundle, &map).unwrap();
    assert_eq!(
        report["current"]["bindings"]["site.storage"]["state"],
        "ambiguous"
    );
    assert_eq!(
        report["current"]["ideal_nodes"]["action.record"]["state"],
        "ambiguous"
    );
    assert!(
        report["current"]["observed_edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["state"] == "unknown_direction")
    );
    assert_eq!(
        report["current"]["comparable_ideal_edges"]["edge.charge.calls_record"],
        json!([])
    );
}

#[test]
fn mapping_cannot_silently_switch_project_or_source_or_use_tampered_observations() {
    let dir = tempfile::tempdir().unwrap();
    let bundle = capture(dir.path(), "capture", &source(), AST_PROFILE);
    let inputs = context(&bundle, AST_PROFILE);
    let path = dir.path().join("mapping.json");
    let mut invalid = mapping();
    invalid["project"] = "another.project".into();
    write(&path, &invalid);
    assert!(reviewed_observations(&model(), &bundle, &path, &inputs).is_err());
    assert!(align(&model(), &bundle, &path).is_err());
    invalid = mapping();
    invalid["source_id"] = "source.different".into();
    write(&path, &invalid);
    assert!(reviewed_observations(&model(), &bundle, &path, &inputs).is_err());
    assert!(align(&model(), &bundle, &path).is_err());
    invalid = mapping();
    invalid["bindings"][0]["targets"][0] = "action.typo".into();
    write(&path, &invalid);
    assert!(align(&model(), &bundle, &path).is_err());
    write(&path, &mapping());
    let projection = bundle.join("observations.json");
    let original = fs::read(&projection).unwrap();
    let mut altered: Value = serde_json::from_slice(&original).unwrap();
    altered["edges"][4]["raw"]["confidence"] = "AMBIGUOUS".into();
    write(&projection, &altered);
    assert!(reviewed_observations(&model(), &bundle, &path, &inputs).is_err());
    fs::write(projection, original).unwrap();
    fs::write(bundle.join("graphify.raw.json"), b"{}").unwrap();
    assert!(align(&model(), &bundle, &path).is_err());
    assert!(reviewed_observations(&model(), &bundle, &path, &inputs).is_err());
}

#[test]
fn reviewed_matches_follow_a_move_without_promoting_shared_or_private_code() {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("mapping.json");
    let mut plan = mapping();
    // Both names are deliberately tempting labels for a built-in relation.
    plan["relations"] = json!({"calls":"imports","contains":"declares_package"});
    write(&map, &plan);
    let mut raw = source();
    raw["edges"][4]["confidence"] = "INFERRED".into();
    let mut helper = raw["nodes"][2].clone();
    helper["id"] = "helper".into();
    helper["label"] = "_private()".into();
    raw["nodes"].as_array_mut().unwrap().push(helper);
    let mut call = raw["edges"][4].clone();
    call["target"] = "helper".into();
    raw["edges"].as_array_mut().unwrap().push(call);
    for name in ["before", "after"] {
        let bundle = capture(dir.path(), name, &raw, AST_PROFILE);
        let inputs = context(&bundle, AST_PROFILE);
        let reviewed = reviewed_observations(&model(), &bundle, &map, &inputs).unwrap();
        assert_eq!(reviewed.report, align(&model(), &bundle, &map).unwrap());
        let current = &reviewed.report["current"];
        assert_eq!(
            current["bindings"]["site.module"]["targets"],
            json!(["component.checkout", "action.checkout"])
        );
        assert_eq!(
            current["unmapped_observations"][0]["location"]["producer_id"],
            "helper"
        );
        let typed = &reviewed.capture;
        assert_eq!(typed.endpoints.len(), 2);
        assert_eq!(typed.facts.len(), 1);
        let fact = &typed.facts[0];
        assert_eq!(reviewed.targets[&fact.from], "action.charge");
        assert_eq!(reviewed.targets[&fact.to], "action.record");
        assert_eq!(fact.relation, Relation::MappedGraphify);
        assert_eq!(fact.direction, Direction::SourceToTarget);
        assert_eq!(
            fact.direction_basis.as_deref(),
            Some("profile:graphify-0.9.75-ast")
        );
        let relation = fact.graphify.as_ref().unwrap();
        assert_eq!(relation.producer_relation, "calls");
        assert_eq!(relation.mapped_relation, "imports");
        assert_eq!(relation.confidence.as_deref(), Some("INFERRED"));
        assert_eq!(fact.evidence.pointer.as_deref(), Some("/edges/4"));
        assert!(!typed.coverage.complete);
        assert_eq!(
            &observation::read(&serde_json::to_vec(typed).unwrap(), &inputs).unwrap(),
            typed
        );
        raw["nodes"][1]["label"] = "StoredReservation".into();
        raw["nodes"][1]["source_file"] = "store.py".into();
        raw["nodes"].as_array_mut().unwrap().reverse();
    }
}

#[test]
fn missing_direction_and_ambiguous_selectors_do_not_explain_a_directed_call() {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("mapping.json");
    write(&map, &mapping());
    let mut raw: Value =
        serde_json::from_str(include_str!("../examples/graphify/export.undirected.json")).unwrap();
    raw["links"][1]["_src"] = "reservation_reservation".into();
    raw["links"][1]["_tgt"] = "reservation_reserve".into();
    raw["links"][1]
        .as_object_mut()
        .unwrap()
        .remove("confidence");
    raw["links"][2]["confidence"] = json!({"score":0.8});
    let bundle = capture(dir.path(), "legacy", &raw, NODE_LINK_PROFILE);
    let inputs = context(&bundle, NODE_LINK_PROFILE);
    let reviewed = reviewed_observations(&model(), &bundle, &map, &inputs).unwrap();
    assert_eq!(reviewed.capture.facts.len(), 2);
    let at = |pointer: &str| {
        reviewed
            .capture
            .facts
            .iter()
            .find(|fact| fact.evidence.pointer.as_deref() == Some(pointer))
            .unwrap()
    };
    assert_eq!(at("/links/0").direction, Direction::Unknown);
    assert_eq!(at("/links/0").direction_basis, None);
    let reversed = at("/links/1");
    assert_eq!(reversed.direction, Direction::SourceToTarget);
    assert_eq!(reversed.direction_basis.as_deref(), Some("/links/1/_src"));
    assert_eq!(reviewed.targets[&reversed.from], "action.record");
    assert_eq!(reviewed.targets[&reversed.to], "action.charge");
    assert_eq!(reversed.graphify.as_ref().unwrap().confidence, None);
    assert_eq!(
        reviewed.report["current"]["observed_edges"][2]["producer_confidence"],
        json!({"score":0.8})
    );
    assert!(!reviewed.capture.coverage.complete);

    let mut raw = source();
    let mut duplicate = raw["nodes"][1].clone();
    duplicate["id"] = "another_id".into();
    raw["nodes"].as_array_mut().unwrap().push(duplicate);
    let bundle = capture(dir.path(), "duplicate", &raw, AST_PROFILE);
    let inputs = context(&bundle, AST_PROFILE);
    let reviewed = reviewed_observations(&model(), &bundle, &map, &inputs).unwrap();
    assert_eq!(
        reviewed.report["current"]["bindings"]["site.storage"]["state"],
        "ambiguous"
    );
    assert!(reviewed.capture.facts.is_empty());
    assert!(!reviewed.targets.values().any(|id| id == "action.record"));
}

#[test]
fn reviewed_observations_require_the_selected_source_profile_version_and_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let map = dir.path().join("mapping.json");
    let mut plan = mapping();
    write(&map, &plan);
    let mut raw: Value =
        serde_json::from_str(include_str!("../examples/graphify/export.undirected.json")).unwrap();
    raw["graph"] = json!({"schema_version":1,"graphify_version":"0.9.75"});
    let bundle = capture(dir.path(), "schema", &raw, SCHEMA_V1_PROFILE);
    let inputs = context(&bundle, SCHEMA_V1_PROFILE);
    let read = |inputs: &Context| reviewed_observations(&model(), &bundle, &map, inputs);
    let reviewed = read(&inputs).unwrap();
    assert_eq!(
        reviewed.capture.facts[0].direction_basis.as_deref(),
        Some("profile:graphify-node-link-v1")
    );
    let mut stale = inputs.clone();
    stale.inventory[0] = Input::from_bytes("graphify.raw.json", b"{}");
    assert!(read(&stale).is_err());
    let mut foreign = inputs.clone();
    foreign.source.id = "source.other".into();
    assert!(read(&foreign).is_err());
    let mut other = inputs.clone();
    other.source.profile = NODE_LINK_PROFILE.into();
    assert!(read(&other).is_err());
    let mut wrong = inputs.clone();
    wrong.source.version = "1.0.0".into();
    assert!(read(&wrong).is_err());

    plan["bindings"][3]["id"] = "site.next2".into();
    write(&map, &plan);
    let changed = read(&inputs).unwrap();
    assert_eq!(reviewed.capture, changed.capture);
    assert_ne!(reviewed.identity().unwrap(), changed.identity().unwrap());
}
