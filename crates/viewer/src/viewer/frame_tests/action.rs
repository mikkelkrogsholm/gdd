use super::*;

#[test]
fn action_tabs_keep_the_override_and_revision_without_a_run_or_source_files() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/cli");
    let local = tempfile::tempdir().unwrap();
    for file in ["gdd.json", "records.json", "claims.md"] {
        fs::copy(source.join(file), local.path().join(file)).unwrap();
    }
    let model = local.path().join("gdd.json");
    let recipient = tempfile::tempdir().unwrap();
    let saved = recipient.path().join("copy.gddview");
    let report = gdd::view::render_view(&model, &saved, &["action.pdd".into()]).unwrap();
    let revision = report["spec_revision"].as_str().unwrap();
    let graph = Graph::load(&model).unwrap();
    local.close().unwrap();

    for (graph, width) in [(graph, 1280.0), (Graph::load(&saved).unwrap(), 320.0)] {
        let detached = graph.input.artifact().is_some();
        let mut window = Window::from_graph(graph);
        window.size.x = width;
        window.search("action.pdd");
        window.key(Key::Enter, Modifiers::NONE);
        let tree = window.frame(vec![]);
        let original = Arc::clone(&window.viewer.graph);
        let visible = window.viewer.visible.nodes.clone();
        let mut last = 0.0;
        for tab in ["Model", "Verify", "Coordinate"] {
            let bounds = widget_bounds(&tree, Role::Button, tab);
            assert!(bounds.left() > last && bounds.right() <= width);
            last = bounds.right();
        }
        window.click(Role::Button, "Verify");
        let verify = window.frame(vec![]);
        assert_labels(
            &verify,
            &[
                "Action override · defensive",
                "Action PDD · UNKNOWN",
                revision,
            ],
        );
        if detached {
            assert_labels(
                &verify,
                &["Open the source model to see check plans. Saved views omit the records."],
            );
        } else {
            window.click(Role::DisclosureTriangle, "rule.pdd · rust-tests");
            assert_labels(
                &window.frame(vec![]),
                &["check.pdd", "Negative control · strict-and-planning"],
            );
        }
        window.click(Role::Button, "Coordinate");
        assert_labels(&window.frame(vec![]), &["No run attached"]);
        window.click(Role::Button, "Model");
        assert!(
            widget(
                &window.frame(vec![]),
                Role::DisclosureTriangle,
                "Action contract"
            )
            .is_some()
        );
        assert_eq!(window.viewer.selected_id(), Some("action.pdd"));
        assert_eq!(window.viewer.visible.nodes, visible);
        assert!(Arc::ptr_eq(&original, &window.viewer.graph));
        assert_eq!(window.viewer.filters.search, "action.pdd");
        assert!(window.viewer.work.report.is_none());
        assert!(window.viewer.work.updates.is_none());
    }
}

#[test]
fn verify_uses_the_selected_concert_action_and_preserves_missing_checks() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/concert-app");
    let local = tempfile::tempdir().unwrap();
    for file in ["HTTP.md", "REQUIREMENTS.md", "DESIGN.md"] {
        fs::copy(source.join(file), local.path().join(file)).unwrap();
    }
    let mut model: Json =
        serde_json::from_slice(&fs::read(source.join("gdd.json")).unwrap()).unwrap();
    model["project"]["verification_profile"] = serde_json::json!({
        "format": "gdd-verification/0.1",
        "default": "standard",
        "overrides": {"action.reserve": "adversarial"}
    });
    model.as_object_mut().unwrap().remove("record_files");
    let path = local.path().join("gdd.json");
    fs::write(&path, serde_json::to_vec(&model).unwrap()).unwrap();

    let mut window = Window::open(&path);
    window.search("action.reserve");
    window.key(Key::Enter, Modifiers::NONE);
    window.click(Role::Button, "Verify");
    let tree = window.frame(vec![]);
    assert_labels(
        &tree,
        &["Action override · adversarial", "Action PDD · UNKNOWN"],
    );
    assert!(
        widget(
            &tree,
            Role::DisclosureTriangle,
            "rule.active_limit · pytest_concert"
        )
        .is_some()
    );
    window.search("action.cancel");
    let tree = window.key(Key::Enter, Modifiers::NONE);
    assert_eq!(window.viewer.selected_id(), Some("action.cancel"));
    assert_labels(
        &tree,
        &["Project default · standard", "Action PDD · UNKNOWN"],
    );
    assert!(widget(&tree, Role::Label, "Action override · adversarial").is_none());
}

#[test]
fn saved_package_pass_cannot_certify_a_replaced_check_on_the_same_graph() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/agent-native");
    let report = gdd::work_overview::WorkReport::read(
        &source.join("model.gdd.json"),
        &source.join("native-run"),
        Some(&source.join("host.acceptance.json")),
    )
    .unwrap();
    assert!(report.overview.acceptance_current);
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let saved = root.join("saved.json");
    fs::write(&saved, serde_json::to_vec(&report).unwrap()).unwrap();
    for file in ["model.gdd.json", "REQUIREMENTS.md"] {
        fs::copy(source.join(file), root.join(file)).unwrap();
    }
    let mut ledger: Json =
        serde_json::from_slice(&fs::read(source.join("model.records.json")).unwrap()).unwrap();
    let records = ledger["records"].as_object_mut().unwrap();
    let old = records.remove("evidence.demo.final").unwrap();
    let check = records.get_mut("check.demo.all").unwrap();
    check["negative_controls"] = serde_json::json!(["Check the new limit."]);
    let digest = gdd::canonical_digest(check);
    assert_ne!(old["check_revision"], digest);
    fs::write(
        root.join("model.records.json"),
        serde_json::to_vec(&ledger).unwrap(),
    )
    .unwrap();
    let mut graph = Graph::load(&root.join("model.gdd.json")).unwrap();
    graph.load_work_report(&saved).unwrap();
    let mut window = Window::from_graph(graph);
    window.click(Role::Button, "action.discount");
    window.click(Role::Button, "Verify");
    window.click(
        Role::DisclosureTriangle,
        "rule.discount_floor · stdlib_unittest",
    );
    let verify = window.frame(vec![]);
    assert_labels(
        &verify,
        &[
            "Action PDD · UNKNOWN",
            "Method result · UNKNOWN",
            "Negative control · Check the new limit.",
            &digest,
        ],
    );
    assert!(widget(&verify, Role::Label, "Assessment at capture: PASS").is_none());
    window.click(Role::Button, "Coordinate");
    let work = window.frame(vec![]);
    assert_labels(
        &work,
        &["Saved package results", "Assessment at capture: PASS"],
    );
}

#[test]
fn verify_tracks_current_package_evidence_across_progress_and_refresh() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/agent-native");
    let model = source.join("model.gdd.json");
    let run = source.join("native-run");
    let host = source.join("host.acceptance.json");
    let current =
        gdd::work_overview::WorkReport::read_for_inspection(&model, &run, Some(&host)).unwrap();
    let saved: gdd::work_overview::WorkReport =
        serde_json::from_slice(&serde_json::to_vec(&current).unwrap()).unwrap();
    assert!(saved.action_plan("action.discount").is_none());
    let mut graph = Graph::load(&model).unwrap();
    graph.work = Some(gdd::work_overview::WorkReport::read(&model, &run, None).unwrap());
    let mut window = Window::from_graph(graph);
    let (sender, receiver) = mpsc::channel();
    window.viewer.work.updates = Some(receiver);
    window.click(Role::Button, "action.discount");
    window.click(Role::Button, "Verify");
    window.click(
        Role::DisclosureTriangle,
        "rule.discount_floor · stdlib_unittest",
    );
    assert_labels(
        &window.frame(vec![]),
        &["Action PDD · UNKNOWN", "Method result · UNKNOWN"],
    );
    sender.send(Ok(current.clone())).unwrap();
    let verify = window.frame(vec![]);
    assert_labels(
        &verify,
        &[
            "Action PDD · UNKNOWN",
            "Method result · PASS",
            &current.overview.code_revision,
        ],
    );
    assert!(widget(&verify, Role::Label, "package.tax").is_none());
    let report = Arc::clone(window.viewer.work.report.as_ref().unwrap());
    window.click(Role::Button, "Coordinate");
    let work = window.frame(vec![]);
    assert!(
        widget(
            &work,
            Role::DisclosureTriangle,
            "package.discount · integrated"
        )
        .is_some()
    );
    window.click(Role::Button, "Progress");
    window.click(Role::Button, "Open graph");
    window.click(Role::Button, "Verify");
    assert_eq!(window.viewer.selected_id(), Some("action.discount"));
    assert!(Arc::ptr_eq(
        &report,
        window.viewer.work.report.as_ref().unwrap()
    ));
    let mut stale = current;
    stale.overview.evidence_revision = Some("old".into());
    sender.send(Ok(stale)).unwrap();
    let verify = window.frame(vec![]);
    assert_labels(
        &verify,
        &["Action PDD · UNKNOWN", "Method result · UNKNOWN"],
    );
    assert!(widget(&verify, Role::Label, "Assessment at capture: PASS").is_none());
}
