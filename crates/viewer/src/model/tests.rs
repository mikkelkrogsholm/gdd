use std::fs;
use std::path::{Path, PathBuf};

use gdd::bundle;
use serde_json::{Value, json};

use super::{Filters, Graph, HumanConcept, Lens, NodeInspection};
use std::collections::BTreeSet;

fn search(lens: Lens, query: &str) -> Filters {
    Filters {
        lens,
        search: query.into(),
        ..Default::default()
    }
}

fn document(format: &str) -> Value {
    json!({
        "format": format,
        "project": {"id": "example.viewer", "title": "Example", "goal": "Preview a graph."},
        "nodes": {
            "node.a": {"kind": "component", "description": "A"},
            "node.b": {"kind": "action", "label": "B", "description": "B"}
        },
        "edges": [
            {"id": "edge.1", "from": "node.a", "relation": "owns", "to": "node.b"},
            {"id": "edge.2", "from": "node.a", "relation": "owns", "to": "node.b"},
            {"id": "edge.3", "from": "node.b", "relation": "owned_by", "to": "node.a"},
            {"id": "edge.4", "from": "node.a", "relation": "uses", "to": "node.a"}
        ]
    })
}

fn load_fixture(source: &str) -> Result<Graph, String> {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("model.gdd.yaml");
    fs::write(&file, source).unwrap();
    Graph::load(&file)
}

fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

#[test]
fn keeps_parallel_reverse_and_self_edges() {
    for format in ["gdd/0.2", "gdd/0.3"] {
        let graph = load_fixture(&document(format).to_string()).unwrap();
        assert_eq!(graph.nodes[0].label, "node.a");
        assert_eq!(graph.nodes[1].label, "B");
        assert_eq!(
            graph
                .edges
                .iter()
                .map(|edge| (edge.id.as_str(), edge.from, edge.to))
                .collect::<Vec<_>>(),
            vec![
                ("edge.1", 0, 1),
                ("edge.2", 0, 1),
                ("edge.3", 1, 0),
                ("edge.4", 0, 0)
            ]
        );
    }
}

#[test]
fn folding_partitions_canonical_ids_after_filtering_and_keeps_representative_loops() {
    let mut model = document("gdd/0.3");
    for community in ["group.z", "group.a"] {
        model["nodes"][community] = json!({"kind":"community","description":community});
    }
    model["nodes"]["group.a"]["label"] = json!("group.a");
    let edges = model["edges"].as_array_mut().unwrap();
    for (id, from, to) in [
        ("member.z", "node.a", "group.z"),
        ("member.a", "node.a", "group.a"),
        ("member.duplicate", "node.a", "group.a"),
        ("member.group", "group.a", "group.z"),
    ] {
        edges.push(json!({"id":id,"from":from,"relation":"member_of","to":to}));
    }
    edges.push(json!({"id":"loop.rep","from":"group.a","relation":"uses","to":"group.a"}));
    let graph = load_fixture(&model.to_string()).unwrap();
    let index = |id: &str| graph.nodes.iter().position(|n| n.id == id).unwrap();
    let ids = |indices: &[usize]| {
        indices
            .iter()
            .map(|&i| graph.edges[i].id.as_str())
            .collect::<Vec<_>>()
    };
    let visible = graph.visible(&Filters::default());
    assert_eq!(visible.communities[0].heading, "1. group.a");
    assert_eq!(visible.communities[0].members, [index("node.a")]);
    assert_eq!(visible.communities[1].heading, "2. z");
    let fold = visible.project(&graph, true);
    let glyph = &fold.glyphs[fold.glyph_for[index("node.a")].unwrap()];
    assert_eq!(graph.nodes[glyph.node].id, "group.a");
    assert_eq!(glyph.members.len(), 2);
    assert_eq!(
        ids(&glyph.internal),
        ["edge.4", "member.a", "member.duplicate"]
    );
    let bundle = |from: &str, to: &str| {
        ids(&fold
            .bundles
            .iter()
            .find(|b| (b.from, b.to) == (index(from), index(to)))
            .unwrap()
            .edges)
    };
    assert_eq!(bundle("group.a", "node.b"), ["edge.1", "edge.2"]);
    assert_eq!(bundle("node.b", "group.a"), ["edge.3"]);
    assert_eq!(bundle("group.a", "group.a"), ["loop.rep"]);
    assert_eq!(bundle("group.a", "group.z"), ["member.z", "member.group"]);

    // Membership is canonical even when the active relation hides every member_of.
    let filtered = graph.visible(&Filters {
        relation: "uses".into(),
        ..Default::default()
    });
    let fold = filtered.project(&graph, true);
    assert_eq!(fold.bundles.len(), 1);
    assert_eq!(ids(&fold.bundles[0].edges), ["loop.rep"]);
    let glyph = &fold.glyphs[fold.glyph_for[index("node.a")].unwrap()];
    assert_eq!(ids(&glyph.internal), ["edge.4"]);

    // A scope with only the other community visible chooses that representative.
    let mut subset = visible;
    subset.nodes.retain(|&i| i != index("group.a"));
    subset.edges.retain(|&i| {
        graph.edges[i].from != index("group.a") && graph.edges[i].to != index("group.a")
    });
    let fold = subset.project(&graph, true);
    let glyph = &fold.glyphs[fold.glyph_for[index("node.a")].unwrap()];
    assert_eq!(graph.nodes[glyph.node].id, "group.z");
    assert_eq!(ids(&glyph.internal), ["edge.4", "member.z"]);
}

#[test]
fn live_and_relocated_views_fold_the_same_filtered_multigraph() {
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("model.json");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/viewer-multigraph.json");
    fs::copy(fixture, &path).unwrap();
    let live = Graph::load(&path).unwrap();
    let recipient = tempfile::tempdir().unwrap();
    let saved = recipient.path().join("shared.gddview");
    gdd::view::render_view(&path, &saved, &[]).unwrap();
    source.close().unwrap();

    for graph in [live, Graph::load(&saved).unwrap()] {
        let visible = graph.visible(&graph.initial_filters());
        let node = |i: usize| graph.nodes[i].id.as_str();
        let edges = |indices: &[usize]| {
            indices
                .iter()
                .map(|&i| graph.edges[i].id.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            visible.nodes.iter().copied().map(node).collect::<Vec<_>>(),
            [
                "action.second",
                "community.backend",
                "community.frontend",
                "component.orphan",
                "constructor",
                "entity.precision"
            ]
        );
        assert_eq!(visible.edges.len(), 8);
        let fold = visible.project(&graph, true);
        let internal = |member: &str| {
            let glyph = fold.glyph_for[graph.actions[member]].unwrap();
            edges(&fold.glyphs[glyph].internal)
        };
        assert_eq!(
            internal("constructor"),
            ["edge.loop", "edge.member_backend"]
        );
        assert_eq!(internal("action.second"), ["edge.second_frontend"]);
        let bundles: Vec<_> = fold
            .bundles
            .iter()
            .map(|b| (node(b.from), node(b.to), edges(&b.edges)))
            .collect();
        assert_eq!(
            bundles,
            [
                (
                    "community.backend",
                    "community.frontend",
                    vec![
                        "edge.call_one",
                        "edge.call_two",
                        "edge.depends",
                        "edge.member_frontend"
                    ]
                ),
                (
                    "community.frontend",
                    "community.backend",
                    vec!["edge.reverse"]
                ),
            ]
        );
    }
}

#[test]
fn rejects_incomplete_or_unresolvable_graphs() {
    for (field, malformed) in [
        ("format", json!("gdd/0.4")),
        ("nodes", json!([])),
        ("nodes", json!({"node.a": ["A", "component", "A"]})),
        ("nodes", json!({"node.a": {"kind": "component"}})),
        ("edges", json!({})),
        ("edges", json!([["edge.1", "node.a", "owns", "node.b"]])),
        ("edges", json!([{"id": "edge.1", "from": "node.a"}])),
        ("includes", json!(["other.gdd.json"])),
        ("includes", json!(null)),
    ] {
        let mut model = document("gdd/0.3");
        model[field] = malformed;
        assert!(load_fixture(&model.to_string()).is_err(), "{field}");
    }
    for field in ["nodes", "edges"] {
        let mut model = document("gdd/0.3");
        model.as_object_mut().unwrap().remove(field);
        assert!(load_fixture(&model.to_string()).is_err(), "{field}");
    }
    let mut model = document("gdd/0.3");
    model["edges"][0]["to"] = json!("node.unknown");
    let error = load_fixture(&model.to_string()).err().unwrap();
    for part in ["model.gdd.yaml/edges/0", "edge.1", "node.unknown"] {
        assert!(error.contains(part), "{error}");
    }
}

#[test]
fn loads_existing_standalone_examples() {
    const CONCERT_NODES: &[&str] = &[
        "action.cancel",
        "action.reserve",
        "community.backend",
        "community.frontend",
        "component.api",
        "component.frontend",
        "component.reservations",
        "component.storage",
        "entity.concert",
        "entity.reservation",
        "machine.reservation",
        "rule.api_boundary",
        "rule.atomicity",
        "rule.authorization",
        "rule.capacity",
        "rule.idempotency",
        "rule.state_machine",
        "scenario.api_boundary",
        "scenario.atomic_failure",
        "scenario.cancel",
        "scenario.cancel_concurrent",
        "scenario.cancel_invalid",
        "scenario.cancel_once",
        "scenario.cancel_unauthenticated",
        "scenario.concert_missing",
        "scenario.concurrent_same_key",
        "scenario.foreign_cancel",
        "scenario.key_conflict",
        "scenario.last_seat",
        "scenario.replay",
        "scenario.replay_after_cancel",
        "scenario.reservation_missing",
        "scenario.reserve",
        "scenario.reserve_invalid",
        "scenario.reserve_unauthenticated",
        "scenario.sold_out",
        "scenario.zero_capacity",
        "screen.reserve",
    ];
    let mut concert_03_nodes = CONCERT_NODES.to_vec();
    concert_03_nodes.extend([
        "community.reservation_feature",
        "rule.design.dry",
        "rule.design.kiss",
        "rule.design.modularity",
        "rule.design.separation_of_concerns",
    ]);
    concert_03_nodes.sort_unstable();

    let product_nodes = [
        "action.reserve",
        "actor.guest",
        "component.booking",
        "component.reservations",
        "entity.performance",
        "entity.reservation",
        "rule.capacity",
        "step.choose",
        "step.reserve",
    ];
    for (name, title, node_ids, edge_count) in [
        (
            "concert.gdd.yaml",
            "Concert seat reservations",
            CONCERT_NODES,
            85,
        ),
        (
            "concert-0.3.gdd.yaml",
            "Concert seat reservations",
            concert_03_nodes.as_slice(),
            87,
        ),
        (
            "product/greenfield.gdd.json",
            "Reserve a seat",
            product_nodes.as_slice(),
            12,
        ),
    ] {
        let graph = Graph::load(&example(name)).unwrap();
        assert_eq!(graph.title(), title);
        assert_eq!(
            graph
                .nodes
                .iter()
                .map(|node| node.id.as_str())
                .collect::<Vec<_>>(),
            node_ids
        );
        assert_eq!(graph.edges.len(), edge_count);
    }
}

fn assert_fragmented_graph(graph: &Graph) {
    assert_eq!(graph.title(), "Fragmented model");
    assert_eq!(
        graph
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        ["component.notes", "entity.note"]
    );
    let [edge] = graph.edges.as_slice() else {
        panic!("expected one edge");
    };
    assert_eq!(edge.id, "edge.note.owner");
    assert_eq!(edge.relation, "owned_by");
    assert_eq!(graph.nodes[edge.from].id, "entity.note");
    assert_eq!(graph.nodes[edge.to].id, "component.notes");
}

#[test]
fn opens_relocated_scoped_view_and_keeps_omitted_connection_in_inspector() {
    let inputs = tempfile::tempdir().unwrap();
    let destination = tempfile::tempdir().unwrap();
    let manifest = inputs.path().join("fragmented.gdd.yaml");
    let model = fs::read_to_string(example("fragmented.gdd.yaml")).unwrap();
    fs::write(
        &manifest,
        model.replace("- note.fragment.yaml", "- ./note.fragment.yaml"),
    )
    .unwrap();
    fs::copy(
        example("note.fragment.yaml"),
        inputs.path().join("note.fragment.yaml"),
    )
    .unwrap();
    let path = destination.path().join("note.gddview");
    gdd::view::render_view(&manifest, &path, &["component.notes".into()]).unwrap();
    let captured = bundle::load_model_only(&manifest);
    inputs.close().unwrap();
    let direct = Graph::from_bundle(captured).unwrap();
    for suffix in ["gddview", "json"] {
        let moved = destination.path().join(format!("received.{suffix}"));
        fs::copy(&path, &moved).unwrap();
        let graph = Graph::load(&moved).unwrap();
        assert_eq!((graph.shown_nodes, graph.shown_edges), (1, 0));
        assert_fragmented_graph(&graph);
        let layout = crate::canvas::Layout::new(&graph);
        assert!(layout.is_ok());
        for graph in [&graph, &direct] {
            let note = &graph.nodes[graph.edges[0].from];
            assert_eq!(note.details.location.file, "./note.fragment.yaml");
            assert_eq!(note.details.location.pointer, "/nodes/entity.note");
            assert_eq!(graph.edges[0].details.location.file, "fragmented.gdd.yaml");
            assert_eq!(graph.edges[0].details.location.pointer, "/edges/0");
        }
    }
}

fn ids(values: &Value) -> BTreeSet<&str> {
    values
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect()
}

// Compare both sides of each visible partition with the portable contract.
fn assert_lenses(graph: &Graph, artifact: &Value) {
    let scope = &artifact["manifest"];
    let all_nodes: BTreeSet<_> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
    let all_edges: BTreeSet<_> = graph.edges.iter().map(|e| e.id.as_str()).collect();
    for lens in [Lens::All, Lens::Journey, Lens::Components, Lens::Data] {
        let visible = graph.visible(&search(lens, ""));
        let nodes = visible
            .nodes
            .iter()
            .map(|&i| graph.nodes[i].id.as_str())
            .collect();
        let edges = visible
            .edges
            .iter()
            .map(|&i| graph.edges[i].id.as_str())
            .collect();
        let view = &artifact["perspectives"]["views"][lens.key()];
        for (all, shown, scope_key, view_key) in [
            (&all_nodes, nodes, "shown_nodes", "node_ids"),
            (&all_edges, edges, "shown_edges", "edge_ids"),
        ] {
            let within = ids(&scope[scope_key]);
            let omitted: BTreeSet<_> = all.difference(&within).copied().collect();
            if lens == Lens::All {
                assert_eq!(shown, within);
            } else {
                let expected = ids(&view["shown"][view_key]);
                let excluded = ids(&view["omitted"][view_key]);
                assert_eq!(shown, within.intersection(&expected).copied().collect());
                assert_eq!(
                    all.difference(&shown).copied().collect::<BTreeSet<_>>(),
                    omitted.union(&excluded).copied().collect()
                );
            }
        }
    }
}

#[test]
fn lenses_keep_canonical_context_and_exact_edge_sets_for_both_inputs() {
    let inputs = tempfile::tempdir().unwrap();
    let model = inputs.path().join("greenfield.gdd.json");
    let extension = inputs.path().join("extensions/product-0.1.json");
    fs::create_dir(extension.parent().unwrap()).unwrap();
    let model_bytes = fs::read(example("product/greenfield.gdd.json")).unwrap();
    let extension_bytes = fs::read(example("product/extensions/product-0.1.json")).unwrap();
    fs::write(&model, &model_bytes).unwrap();
    fs::write(&extension, &extension_bytes).unwrap();
    let destination = tempfile::tempdir().unwrap();
    let full_view = destination.path().join("full.gddview");
    let scoped_view = destination.path().join("scope.gddview");
    gdd::view::render_view(&model, &full_view, &[]).unwrap();
    gdd::view::render_view(&model, &scoped_view, &["actor.guest".into()]).unwrap();
    let raw = Graph::load(&model).unwrap();
    let captured = bundle::load_model_only(&model);
    assert_eq!(fs::read(&model).unwrap(), model_bytes);
    assert_eq!(fs::read(&extension).unwrap(), extension_bytes);
    inputs.close().unwrap();

    let full_bytes = fs::read(&full_view).unwrap();
    let full: Value = serde_json::from_slice(&full_bytes).unwrap();
    for graph in [
        raw,
        Graph::from_bundle(captured).unwrap(),
        Graph::load(&full_view).unwrap(),
    ] {
        assert_lenses(&graph, &full);
        let steps = graph.visible(&Filters {
            kind: "gdd.product.journey_step".into(),
            ..search(Lens::Components, " STEP.")
        });
        assert_eq!(
            steps
                .nodes
                .iter()
                .map(|&i| graph.nodes[i].id.as_str())
                .collect::<Vec<_>>(),
            ["step.choose", "step.reserve"]
        );
        // Both contextual nodes survive, but their journey-only edge must be omitted.
        assert!(steps.edges.is_empty());
        let journey = graph.visible(&Filters {
            kind: "gdd.product.journey_step".into(),
            ..search(Lens::Journey, "step.")
        });
        assert_eq!(journey.edges.len(), 1);
        assert_eq!(graph.edges[journey.edges[0]].id, "edge.choose.reserve");
        let step = &graph.nodes[steps.nodes[0]];
        assert!(
            matches!(&step.human, Some(HumanConcept::Step { action, response })
            if action.as_deref() == Some("Select a performance.") && response.as_deref() == Some("Show available seats."))
        );
        let actor = &graph.nodes[graph
            .visible(&search(Lens::Journey, "A human guest."))
            .nodes[0]];
        assert!(
            matches!(&actor.human, Some(HumanConcept::Actor { goal }) if goal.as_deref() == Some("Reserve a seat."))
        );
    }
    let scoped_bytes = fs::read(&scoped_view).unwrap();
    let scoped = Graph::load(&scoped_view).unwrap();
    assert!(scoped.shown_nodes < scoped.nodes.len());
    assert_lenses(&scoped, &serde_json::from_slice(&scoped_bytes).unwrap());
    assert_eq!(fs::read(full_view).unwrap(), full_bytes);
    assert_eq!(fs::read(scoped_view).unwrap(), scoped_bytes);
}

#[test]
fn boundary_inspection_survives_relocation_and_uses_the_saved_scope() {
    let inputs = tempfile::tempdir().unwrap();
    let model = inputs.path().join("concert.gdd.yaml");
    fs::copy(example("concert-0.3.gdd.yaml"), &model).unwrap();
    let records = "concert-0.3.records.yaml";
    fs::copy(example(records), inputs.path().join(records)).unwrap();
    let output = tempfile::tempdir().unwrap();
    let full = output.path().join("full.gddview");
    let scoped = output.path().join("scoped.gddview");
    let community = "community.reservation_feature";
    let provider = "component.reservations";
    let action = "action.reserve";
    let call = "edge.screen.reserve.calls";
    gdd::view::render_view(&model, &full, &[]).unwrap();
    gdd::view::render_view(&model, &scoped, &[community.into()]).unwrap();
    let capture = bundle::load_model_only(&model);
    inputs.close().unwrap();

    for graph in [
        Graph::from_bundle(capture).unwrap(),
        Graph::load(&full).unwrap(),
    ] {
        let component = graph.nodes.iter().find(|n| n.id == provider).unwrap();
        let NodeInspection::Component {
            boundary: Some(boundary),
            interfaces: Some(actions),
        } = &component.inspection
        else {
            panic!("missing component boundary");
        };
        assert!(
            boundary["responsibility"]
                .as_str()
                .unwrap()
                .contains("reservation rules")
        );
        assert!(
            boundary["rationale"]
                .as_str()
                .unwrap()
                .contains("atomicity")
        );
        assert!(boundary["excludes"].as_array().unwrap().len() == 2);
        assert!(actions.iter().any(|id| id == action));
        let target = &graph.nodes[graph.actions[action]];
        assert_eq!(target.id, action);
        assert!(
            matches!(&target.inspection, NodeInspection::Action {contract: Some(text)} if text.contains("postconditions"))
        );

        let communities = &graph.boundaries().unwrap()["communities"];
        let feature = &communities[community];
        assert_eq!(feature["membership_basis"][provider], json!([action]));
        assert!(
            feature["public_contracts"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["provider"] == provider && c["action"] == action)
        );
        assert!(ids(&feature["calls"]["internal"]).contains(call));
        assert!(ids(&communities["community.backend"]["calls"]["inbound"]).contains(call));
    }

    let graph = Graph::load(&scoped).unwrap();
    let feature = &graph.boundaries().unwrap()["communities"][community];
    assert_eq!(feature["membership_basis"], json!({}));
    assert_eq!(feature["public_contracts"], json!([]));
    assert!(ids(&feature["omitted_calls"]).contains(call));
    assert!(ids(&feature["omitted_components"]).contains(provider));
    assert!(graph.actions[action] >= graph.shown_nodes);
}

#[test]
fn boundary_inspector_distinguishes_unknown_and_empty_declarations() {
    let graph = load_fixture(&json!({
        "format": "gdd/0.3",
        "project": {"id": "sketch", "title": "Sketch", "goal": "Explore boundaries."},
        "nodes": {
            "a": {"kind": "component", "description": "Partial", "boundary": {"responsibility": "A"}},
            "b": {"kind": "component", "description": "Declared", "interfaces": [], "boundary": {"excludes": []}},
            "group": {"kind": "community", "description": "Shared"},
            "orphan": {"kind": "action", "description": "Owner unknown"}
        },
        "edges": [
            {"id": "a.group", "from": "a", "relation": "member_of", "to": "group"},
            {"id": "orphan.group", "from": "orphan", "relation": "member_of", "to": "group"},
            {"id": "unresolved.call", "from": "a", "relation": "calls", "to": "orphan"}
        ]
    }).to_string()).unwrap();
    let boundaries = graph.boundaries().unwrap();
    let group = &boundaries["communities"]["group"];
    assert_eq!(group["unresolved_members"], json!(["orphan"]));
    assert_eq!(group["calls"]["unresolved"], json!(["unresolved.call"]));
    assert_eq!(boundaries["components"]["a"]["interfaces_known"], false);
    assert!(
        matches!(&graph.nodes[0].inspection, NodeInspection::Component {boundary: Some(b), interfaces: None} if b.get("excludes").is_none())
    );
    assert!(
        matches!(&graph.nodes[1].inspection, NodeInspection::Component {boundary: Some(b), interfaces: Some(ids)} if b["excludes"] == json!([]) && ids.is_empty())
    );
}

#[test]
fn full_record_search_and_combined_filters_agree_for_models_and_saved_views() {
    let model = json!({
        "format": "gdd/0.2",
        "project": {"id": "example", "title": "Filters", "goal": "Inspect a graph."},
        "nodes": {
            "a": {"kind": "action", "description": "First"},
            "b": {"kind": "action", "description": "Second"},
            "c": {"kind": "community", "description": "Shared"},
            "d": {"kind": "community", "description": "Other"},
            "e": {"kind": "entity", "description": "Exact minimum",
                  "fields": {"count": {"type": "integer", "minimum": 9007199254740993_u64}}}
        },
        "edges": [
            {"id": "call", "from": "a", "to": "b", "relation": "calls", "description": "A unique witness"},
            {"id": "depends", "from": "a", "to": "b", "relation": "depends_on"},
            {"id": "ac", "from": "a", "to": "c", "relation": "member_of"},
            {"id": "bc", "from": "b", "to": "c", "relation": "member_of"},
            {"id": "ad", "from": "a", "to": "d", "relation": "member_of"}
        ]
    });
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("source.gdd.json");
    let full = directory.path().join("full.gddview");
    let scoped = directory.path().join("scoped.gddview");
    fs::write(&path, model.to_string()).unwrap();
    gdd::view::render_view(&path, &full, &[]).unwrap();
    gdd::view::render_view(&path, &scoped, &["b".into()]).unwrap();

    for graph in [Graph::load(&path).unwrap(), Graph::load(&full).unwrap()] {
        let mut filters = search(Lens::All, r#""minimum": 9007199254740993"#);
        let exact = graph.visible(&filters);
        assert_eq!(exact.nodes.len(), 1);
        assert_eq!(graph.nodes[exact.nodes[0]].id, "e");
        filters.search = "9007199254740992".into();
        assert!(graph.visible(&filters).nodes.is_empty());

        filters.search = "  UNIQUE witness ".into();
        filters.kind = "action".into();
        filters.community = "c".into();
        let both = graph.visible(&filters);
        assert_eq!(
            both.nodes
                .iter()
                .map(|&i| graph.nodes[i].id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert_eq!(
            both.edges
                .iter()
                .map(|&i| graph.edges[i].id.as_str())
                .collect::<Vec<_>>(),
            ["call", "depends"]
        );
        filters.relation = "depends_on".into();
        let parallel = graph.visible(&filters);
        assert_eq!(parallel.nodes, both.nodes);
        assert_eq!(parallel.edges.len(), 1);
        assert_eq!(graph.edges[parallel.edges[0]].id, "depends");
        filters.community = "d".into();
        let overlap = graph.visible(&filters);
        assert_eq!(overlap.nodes, [both.nodes[0]]);
        assert!(overlap.edges.is_empty());

        let community = graph.visible(&Filters {
            community: "d".into(),
            ..Default::default()
        });
        assert_eq!(
            community
                .nodes
                .iter()
                .map(|&i| graph.nodes[i].id.as_str())
                .collect::<Vec<_>>(),
            ["a", "d"]
        );
    }
    let graph = Graph::load(&scoped).unwrap();
    let witness = graph.visible(&search(Lens::All, "unique witness"));
    assert_eq!(witness.nodes.len(), 1);
    assert_eq!(graph.nodes[witness.nodes[0]].id, "b");
    assert!(witness.edges.is_empty());
}

#[test]
fn legacy_and_unadmitted_models_have_distinct_empty_perspectives() {
    let legacy = Graph::load(&example("concert.gdd.yaml")).unwrap();
    assert!(legacy.boundaries().is_none());
    let api = legacy
        .nodes
        .iter()
        .find(|n| n.id == "component.api")
        .unwrap();
    assert!(
        matches!(&api.inspection, NodeInspection::Component {boundary: None, interfaces: Some(ids)} if ids.iter().any(|id| id == "action.reserve"))
    );
    assert!(!legacy.perspectives.as_ref().unwrap().has_product_extension);
    assert!(legacy.visible(&search(Lens::Journey, "")).nodes.is_empty());
    assert!(
        !legacy
            .visible(&search(Lens::Components, ""))
            .nodes
            .is_empty()
    );
    assert!(!legacy.visible(&search(Lens::Data, "")).edges.is_empty());
    let graph = load_fixture(&document("gdd/0.3").to_string()).unwrap();
    assert!(graph.perspectives.is_err());
    assert!(graph.boundaries().is_none());
    assert_eq!(graph.visible(&search(Lens::All, "")).edges.len(), 4);
    assert!(
        graph
            .visible(&search(Lens::Components, ""))
            .nodes
            .is_empty()
    );
}

#[test]
fn a_repinned_product_definition_keeps_the_preview_and_reports_unsupported_semantics() {
    let dir = tempfile::tempdir().unwrap();
    let ext = dir.path().join("product.json");
    let mut bytes = fs::read(example("product/extensions/product-0.1.json")).unwrap();
    bytes.push(b'\n');
    fs::write(&ext, bytes).unwrap();
    let definition = bundle::load_model_only(&ext);
    let mut model: Value =
        serde_json::from_slice(&fs::read(example("product/partial.gdd.json")).unwrap()).unwrap();
    let declaration = &mut model["extensions"]["extension.product"];
    declaration["path"] = json!("product.json");
    declaration["sha256"] = json!(definition.root_document().unwrap().asset.sha256);
    let path = dir.path().join("model.json");
    fs::write(&path, model.to_string()).unwrap();

    let graph = Graph::load(&path).unwrap();
    assert!(
        graph
            .perspectives
            .as_ref()
            .err()
            .unwrap()
            .contains("Unsupported gdd.product semantics")
    );
    assert_eq!(graph.visible(&search(Lens::All, "")).nodes.len(), 2);
    assert!(graph.visible(&search(Lens::Journey, "")).nodes.is_empty());
}

#[test]
fn edited_perspective_ids_cannot_escape_the_canonical_graph() {
    let destination = tempfile::tempdir().unwrap();
    let file = destination.path().join("partial.gddview");
    gdd::view::render_view(
        &example("product/partial.gdd.json"),
        &file,
        &["step.reserve".into()],
    )
    .unwrap();
    let source: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for pointer in [
        "/perspectives/gaps/0/node_id",
        "/perspectives/views/journey/shown/node_ids/0",
    ] {
        let mut altered = source.clone();
        *altered.pointer_mut(pointer).unwrap() = json!("missing.node");
        let graph = Graph::from_artifact(&serde_json::to_vec(&altered).unwrap()).unwrap();
        assert!(
            graph
                .perspectives
                .as_ref()
                .err()
                .unwrap()
                .contains("missing.node")
        );
        assert_eq!(graph.visible(&search(Lens::All, "")).nodes.len(), 1);
        assert!(graph.visible(&search(Lens::Journey, "")).nodes.is_empty());
    }
}

#[test]
fn opens_fragmented_example() {
    let graph = Graph::load(&example("fragmented.gdd.yaml")).unwrap();
    assert_fragmented_graph(&graph);
}

#[test]
fn projects_retained_bundle_after_source_files_are_removed() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("fragmented.gdd.yaml");
    let fragment = root.path().join("note.fragment.yaml");
    fs::copy(example("fragmented.gdd.yaml"), &manifest).unwrap();
    fs::copy(example("note.fragment.yaml"), &fragment).unwrap();
    let bundle = bundle::load(&manifest);
    fs::remove_file(&manifest).unwrap();
    fs::remove_file(&fragment).unwrap();
    let graph = Graph::from_bundle(bundle).unwrap();
    assert_fragmented_graph(&graph);
}

#[test]
fn rejects_bad_fragments_with_source_diagnostics() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("fragmented.gdd.yaml");
    let fragment = root.path().join("note.fragment.yaml");
    fs::copy(example("fragmented.gdd.yaml"), &manifest).unwrap();

    let error = Graph::load(&manifest).err().unwrap();
    assert!(
        error.contains("note.fragment.yaml") && error.contains("SOURCE_UNAVAILABLE"),
        "{error}"
    );

    let source = fs::read_to_string(example("note.fragment.yaml")).unwrap();
    fs::write(
        &fragment,
        source.replace("entity.note:", "component.notes:"),
    )
    .unwrap();
    let error = Graph::load(&manifest).err().unwrap();
    assert!(
        error.contains("note.fragment.yaml/nodes/component.notes")
            && error.contains("ID_COLLISION"),
        "{error}"
    );
}

#[test]
fn shared_loader_checks_node_ids_and_ignored_fields() {
    let json = document("gdd/0.3").to_string();
    for (source, expected) in [
        (
            json.replace(
                r#""nodes":{"#,
                r#""nodes":{"node.a":{},"#,
            ),
            "Duplicate mapping key \"node.a\"",
        ),
        (
            json.replace(
                r#""kind":"component""#,
                r#""kind":"component","annotations":{"x":1,"x":2}"#,
            ),
            "Duplicate mapping key \"x\"",
        ),
        (
            json.replace(
                r#""kind":"component""#,
                r#""kind":"component","annotations":{"<<":2}"#,
            ),
            "Merge keys are forbidden",
        ),
        (
            json.replace(
                r#""kind":"component""#,
                &format!(r#""kind":"component","annotations":{{"deep":{}0{}}}"#, "[".repeat(253), "]".repeat(253)),
            ),
            "nesting limit",
        ),
        (
            json.replace(r#""id":"edge.2""#, r#""id":"edge.1""#),
            "ID_COLLISION",
        ),
        (
            "format: gdd/0.3\nproject: {title: Example}\nnodes: {}\nedges: []\nannotations: &forbidden 1".into(),
            "Anchors and aliases are forbidden",
        ),
    ] {
        let error = load_fixture(&source).err().unwrap();
        assert!(error.contains(expected), "{error}");
    }
    let with_deep_value = json.replace(
        r#""kind":"component""#,
        &format!(
            r#""kind":"component","annotations":{{"deep":{}0{}}}"#,
            "[".repeat(252),
            "]".repeat(252)
        ),
    );
    assert!(load_fixture(&with_deep_value).is_ok());
}
