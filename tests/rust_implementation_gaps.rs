//! The expected paths are independent of the workspace publisher's bindings.
use gdd::workspace::{self, Reader};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn write(path: &Path, doc: &Value) {
    fs::write(path, serde_json::to_vec_pretty(doc).unwrap()).unwrap();
}

fn expectations() -> Value {
    json!({
        "format":"gdd-implementation-coverage/0.1",
        "graph":"shop",
        "expectations":[{"path":"price.rs","actions":["action.quote","action.order"]}]
    })
}

fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut model = json!({
        "format":"gdd/0.3",
        "project":{"id":"example.shop","title":"Shop","goal":"Use current prices."},
        "nodes":{"component.shop":{"kind":"component","description":"Shop"}},
        "edges":[]
    });
    for name in ["quote", "order"] {
        let action = format!("action.{name}");
        let scenario = format!("scenario.{name}");
        model["nodes"][&action] = json!({"kind":"action","description":name});
        model["nodes"][&scenario] = json!({
            "kind":"scenario","description":name,
            "scenario":{"category":"normal","given":"An item.","when":name,"then":"Priced."}
        });
        model["edges"].as_array_mut().unwrap().extend([
            json!({"id":format!("owner.{name}"),"from":action,"to":"component.shop","relation":"owned_by"}),
            json!({"id":format!("example.{name}"),"from":scenario,"to":action,"relation":"exercises"}),
        ]);
    }
    write(&dir.join("model.json"), &model);
    write(&dir.join("map.json"), &expectations());
    fs::write(dir.join("price.rs"), "old price").unwrap();
    temp
}

fn publish(dir: &Path, index: &str, with_review: bool) -> Reader {
    let mut manifest = json!({
        "format":"gdd-workspace/0.1","id":"example",
        "repositories":{"app":{"path":".","revision":"worktree"}},
        "graphs":{"shop":{"repository":"app","model":"model.json","bindings":{
            "component.shop":{"path":"price.rs","symbol":"prices"},
            "action.order":{"path":"price.rs","symbol":"order_price"}
        }}}
    });
    if with_review {
        manifest["graphs"]["shop"]["bindings"]["scenario.quote"] =
            json!({"path":"price.rs","symbol":"quote_price"});
    }
    let path = dir.join("workspace.json");
    write(&path, &manifest);
    workspace::build(&path, &dir.join(index), None).unwrap()
}

fn gaps(dir: &Path, index: &str, args: &[&str], code: i32) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(dir)
        .args([
            "gaps",
            "model.json",
            "--implementation",
            "map.json",
            "--index",
            index,
        ])
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{args:?} {} {}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    if out.stdout.is_empty() {
        assert!(!out.stderr.is_empty());
        return Value::Null;
    }
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn losing_the_scenario_binding_loses_exactly_one_comparison_input() {
    let temp = fixture();
    let dir = temp.path();
    let mut covered = publish(dir, "covered", true);
    let mut broken = publish(dir, "broken", false);
    let ok = gaps(dir, "covered", &["--changed", "price.rs", "--check"], 0);
    assert_eq!(ok["format"], "gdd-gaps/0.1");
    assert_eq!(ok["findings"], json!([]));
    let report = gaps(dir, "broken", &[], 0);
    assert_eq!(report, gaps(dir, "broken", &["--check"], 1));
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["target"], "action.quote");
    assert_eq!(findings[0]["kind"], "implementation");
    assert_eq!(findings[0]["key"], "UNREACHABLE_IMPLEMENTATION/price.rs");

    // Independently change only the file. Which conclusions actually reopen?
    fs::write(dir.join("price.rs"), "new price").unwrap();
    for (before, review, index, expected) in [
        (&mut covered, true, "covered2", "RECHECK"),
        (&mut broken, false, "broken2", "UNCHANGED"),
    ] {
        let mut after = publish(dir, index, review);
        let results = workspace::compare(before, &mut after, &[])
            .unwrap()
            .conclusions;
        assert_eq!(results["shop::action.order"].basis, "RECHECK");
        assert_eq!(results["shop::action.quote"].basis, expected);
    }
}

#[test]
fn a_component_binding_counts_only_if_it_is_a_comparison_input() {
    let temp = fixture();
    let dir = temp.path();
    let path = dir.join("model.json");
    let mut model: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    model["edges"].as_array_mut().unwrap().push(json!({
        "id":"uses.price","from":"action.quote","to":"component.shop","relation":"depends_on"
    }));
    write(&path, &model);
    let mut before = publish(dir, "before", false);
    assert_eq!(gaps(dir, "before", &["--check"], 0)["findings"], json!([]));
    fs::write(dir.join("price.rs"), "changed").unwrap();
    let mut after = publish(dir, "after", false);
    let results = workspace::compare(&mut before, &mut after, &[])
        .unwrap()
        .conclusions;
    assert_eq!(
        results["shop::action.quote"].changed_inputs,
        ["shop::component.shop"]
    );
}

#[test]
fn the_same_path_in_a_reachable_foreign_repository_cannot_cover_a_local_file() {
    let temp = fixture();
    let dir = temp.path();
    publish(dir, "local", false);
    let path = dir.join("workspace.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let foreign = dir.join("foreign");
    fs::create_dir(&foreign).unwrap();
    fs::copy(dir.join("model.json"), foreign.join("model.json")).unwrap();
    fs::write(foreign.join("price.rs"), "foreign price").unwrap();
    manifest["repositories"]["external"] = json!({"path":"foreign","revision":"worktree"});
    manifest["graphs"]["other"] = json!({
        "repository":"external","model":"model.json",
        "bindings":{"action.quote":{"path":"price.rs","symbol":"foreign_quote"}}
    });
    manifest["links"] = json!([{
        "id":"asks.other","from":"shop::action.quote","to":"other::action.quote",
        "relation":"depends_on","basis":"declared","source":"review"
    }]);
    write(&path, &manifest);
    let mut before = workspace::build(&path, &dir.join("before"), None).unwrap();
    assert!(before.index.gaps.is_empty(), "{:?}", before.index.gaps);
    let report = gaps(dir, "before", &["--check"], 1);
    assert_eq!(report["findings"][0]["target"], "action.quote");
    fs::write(foreign.join("price.rs"), "changed").unwrap();
    let mut after = workspace::build(&path, &dir.join("after"), None).unwrap();
    let results = workspace::compare(&mut before, &mut after, &[])
        .unwrap()
        .conclusions;
    assert_eq!(
        results["shop::action.quote"].changed_inputs,
        ["other::action.quote"]
    );
}

#[test]
fn changed_files_need_independent_expectations_even_with_a_scope() {
    let temp = fixture();
    let dir = temp.path();
    publish(dir, "index", true);
    let report = gaps(
        dir,
        "index",
        &["--check", "--changed", "new.rs", "--changed", "price.rs"],
        1,
    );
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["key"], "UNMAPPED_CHANGE");
    assert_eq!(report["findings"][0]["target"], "new.rs");
    assert!(
        gaps(
            dir,
            "index",
            &["--scope", "action.order", "--changed", "new.rs"],
            2
        )
        .is_null()
    );
}

#[test]
fn malformed_maps_and_ambiguous_or_foreign_targets_are_rejected() {
    let temp = fixture();
    let dir = temp.path();
    publish(dir, "index", true);
    let path = dir.join("map.json");
    let valid = expectations();
    for (pointer, value) in [
        ("/format", json!("gdd-implementation-coverage/9")),
        ("/graph", json!("elsewhere")),
        ("/expectations", json!([])),
        (
            "/expectations",
            json!([valid["expectations"][0], valid["expectations"][0]]),
        ),
        ("/expectations/0/path", json!("../price.rs")),
        ("/expectations/0/actions", json!([])),
        (
            "/expectations/0/actions",
            json!(["action.quote", "action.quote"]),
        ),
        ("/expectations/0/actions", json!(["shop::action.quote"])),
        ("/expectations/0/actions", json!(["action.missing"])),
        ("/expectations/0/actions", json!(["component.shop"])),
    ] {
        let mut map = valid.clone();
        *map.pointer_mut(pointer).unwrap() = value;
        write(&path, &map);
        assert!(gaps(dir, "index", &[], 1).is_null(), "{map}");
    }
    fs::write(
        &path,
        format!(r#"{{"graph":"shop",{}"#, &valid.to_string()[1..]),
    )
    .unwrap();
    assert!(gaps(dir, "index", &[], 1).is_null());
    write(&path, &valid);
    for args in [
        &["--changed", "/absolute.rs"][..],
        &["--changed", "price.rs", "--changed", "price.rs"],
    ] {
        assert!(gaps(dir, "index", args, 1).is_null());
    }
}

#[test]
fn stale_incomplete_and_unreadable_publications_cannot_clear_a_map() {
    let temp = fixture();
    let dir = temp.path();
    let mut reader = publish(dir, "index", true);
    fs::remove_file(dir.join("price.rs")).unwrap();
    assert!(!publish(dir, "incomplete", true).index.gaps.is_empty());
    assert!(gaps(dir, "incomplete", &[], 1).is_null());

    let path = dir.join("model.json");
    let model = fs::read(&path).unwrap();
    let mut changed: Value = serde_json::from_slice(&model).unwrap();
    changed["project"]["title"] = json!("Another title");
    write(&path, &changed);
    assert!(gaps(dir, "index", &[], 1).is_null());
    fs::write(&path, model).unwrap();
    let review = reader.find("scenario.quote", None, 1).unwrap();
    let digest = &review.matches["shop::scenario.quote"].object;
    fs::remove_file(dir.join(format!("index/objects/{digest}.json"))).unwrap();
    assert!(gaps(dir, "index", &[], 1).is_null());
}
