#[path = "blood/fixture.rs"]
mod fixture;
use fixture::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn directed_witness_only() {
    let temp = tempfile::tempdir().unwrap();
    let d = temp.path();
    let data = calls();
    let mut c = sample(d, ban(), data.clone());
    assert_eq!(
        read(d, &c, 1)["checks"][0]["witness"],
        json!({"caller":"pricing.total","callee":"pricing.price.quote","file":"main.blood","line":15})
    );
    for (pointer, value) in [
        ("/binding", json!("pricing.total")),
        ("/callers/0/name", json!("other.total")),
        ("/edges", json!("types")),
        ("/count", json!(2)),
        ("/callers/0/depth", json!(2)),
    ] {
        let mut bad = data.clone();
        *bad.pointer_mut(pointer).unwrap() = value;
        c["query"]["stdout"] = json!(bad.to_string());
        read(d, &c, 2);
    }
    let mut reverse = data.clone();
    reverse["target"] = json!("pricing.total");
    reverse["binding"] = json!("pricing.total");
    reverse["callers"][0]["name"] = json!("pricing.price.quote");
    reverse["callers"][0]["binding"] = json!("pricing.price.quote");
    let mut namesake = data.clone();
    namesake["callers"][0]["name"] = json!("other.total");
    namesake["callers"][0]["binding"] = json!("other.total");
    let mut duplicate = data.clone();
    duplicate["count"] = json!(2);
    duplicate["callers"] = json!([data["callers"][0], data["callers"][0]]);
    let mut truncated = data.clone();
    truncated["truncated"] = json!(true);
    let mut empty = data;
    empty["callers"] = json!([]);
    empty["count"] = json!(0);
    for bad in [
        reverse,
        namesake,
        duplicate,
        truncated,
        empty,
        json!({"deps":[]}),
    ] {
        c["query"]["stdout"] = json!(bad.to_string());
        read(d, &c, 2);
    }
}

#[test]
fn named_test_needs_fresh_attributable_execution() {
    let temp = tempfile::tempdir().unwrap();
    let d = temp.path();
    let mut c = sample(d, json!({"kind":"test","name":NAME}), named());
    read(d, &c, 0);
    for (pointer, value) in [
        ("/choices", json!([])),
        ("/choices/0/name", json!("pricing.greets")),
        ("/cached", json!(1)),
        ("/refused", json!(1)),
        ("/evaluated", json!("old")),
        ("/choices/0/observation/budget_reached", json!(true)),
    ] {
        let mut bad = named();
        *bad.pointer_mut(pointer).unwrap() = value;
        c["query"]["stdout"] = json!(bad.to_string());
        read(d, &c, 2);
    }
    let mut failed = named();
    failed["exit_code"] = json!(1);
    failed["ok"] = json!(false);
    failed["passed"] = json!(0);
    failed["failed"] = json!(1);
    failed["choices"][0]["observation"]["stop"] = json!("Failed");
    failed["choices"][0]["observation"]["detail"] =
        json!("blood failure: assert failed in pricing:pricing.price_is_correct");
    c["query"]["exit"] = json!(1);
    c["query"]["stdout"] = json!(failed.to_string());
    read(d, &c, 1);
    c["query"] = Value::Null;
    read(d, &c, 2);
}

#[test]
fn only_reviewed_blood_builds_and_stores_are_accepted() {
    let temp = tempfile::tempdir().unwrap();
    let d = temp.path();
    let mut c = sample(d, json!({"kind":"test","name":NAME}), named());
    read(d, &c, 0);
    for supported in [
        "blood 0.0.26 (#be87d287, store vintage #33f2e756)",
        "blood 0.0.27 (#ec1d035d, store vintage #b6a0044a)",
        "blood 0.0.28 (#cfa97bf2, store vintage #b6a0044a)",
        "blood 0.0.29 (#3a183ba2, store vintage #0a10e4f8)",
        "blood 0.0.30 (#a0f93d20, store vintage #0a10e4f8)",
    ] {
        c["version"] = json!(supported);
        read(d, &c, 0);
    }
    for unsupported in [
        "blood 0.0.26 (#be87d287, store vintage #e480e909)",
        "blood 0.0.26 (#39b35b9a, store vintage #33f2e756)",
        "blood 0.0.27 (#be87d287, store vintage #33f2e756)",
        "blood 0.0.28 (#ec1d035d, store vintage #b6a0044a)",
        "blood 0.0.28 (#cfa97bf2, store vintage #33f2e756)",
        "blood 0.0.29 (#cfa97bf2, store vintage #b6a0044a)",
        "blood 0.0.30 (#3a183ba2, store vintage #0a10e4f8)",
        "blood 0.0.30 (#a0f93d20, store vintage #b6a0044a)",
        "blood 0.0.31 (#a0f93d20, store vintage #0a10e4f8)",
    ] {
        c["version"] = json!(unsupported);
        read(d, &c, 2);
    }
}

#[test]
fn offline_revision_and_identity() {
    let temp = tempfile::tempdir().unwrap();
    let d = temp.path();
    let mut c = sample(d, json!({"kind":"test","name":NAME}), named());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let sentinel = d.join("blood");
        fs::write(&sentinel, "#!/bin/sh\necho called > called\n").unwrap();
        fs::set_permissions(sentinel, fs::Permissions::from_mode(0o755)).unwrap();
    }
    read(d, &c, 0);
    price(d, 41);
    read(d, &c, 2);
    price(d, 42);
    read(d, &c, 0);
    fs::write(d.join("pricing/new.blood"), "").unwrap();
    read(d, &c, 2);
    fs::remove_file(d.join("pricing/new.blood")).unwrap();
    c["compiler_sha256"] = json!("b".repeat(64));
    read(d, &c, 2);
    assert!(!d.join("called").exists());
}

#[test]
#[ignore = "Requires an explicitly reviewed BLOOD_BIN 0.0.25 through 0.0.30"]
fn real_pricing() {
    let temp = tempfile::tempdir().unwrap();
    let d = temp.path();
    let compiler = std::env::var("BLOOD_BIN").unwrap();
    let digest = gdd::sha256(&fs::read(&compiler).unwrap());
    let version = String::from_utf8(
        std::process::Command::new(&compiler)
            .arg("--version")
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let run = |expected| {
        let path = d.join("out.json");
        let out = command(d, "capture-blood")
            .env("BLOOD_TOOLCHAIN", "invalid-toolchain")
            .args(["--compiler", &compiler, "--output", "out.json"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let c: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(c["version"], version.trim());
        fs::remove_file(path).unwrap();
        read(d, &c, expected)
    };
    setup(d, json!({"kind":"typecheck"}), &digest);
    run(0);
    setup(d, ban(), &digest);
    assert_eq!(run(1)["checks"][0]["witness"]["line"], 15);
    let src = d.join("pricing/main.blood");
    let original = fs::read_to_string(&src).unwrap();
    fs::write(&src, original.replace("price.quote()", "42")).unwrap();
    run(0);
    fs::write(
        &src,
        original.replace("price.quote()", "indirect()")
            + "\npub fn indirect() -> u64 { price.quote() }\n",
    )
    .unwrap();
    run(0);
    fs::write(&src, original).unwrap();
    run(1);
    setup(d, json!({"kind":"test","name":NAME}), &digest);
    run(0);
    price(d, 41);
    assert_eq!(
        run(1)["checks"][0]["reason"],
        "Named Blood assertion failed."
    );
    price(d, 42);
    run(0);
    setup(d, json!({"kind":"test","name":"pricing.greets"}), &digest);
    price(d, 41);
    run(0);
}

#[test]
fn absence_needs_complete_matching_coverage() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let mut empty = calls();
    empty["count"] = json!(0);
    empty["callers"] = json!([]);
    let mut c = sample(d, ban(), empty.clone());
    read(d, &c, 2);
    let mut all = empty.clone();
    all["mode"] = json!("all");
    let outline = json!({"skipped":0,"outline":[{"name":"pricing.total","kind":"fn","file":"main.blood"},{"name":"pricing.price.quote","kind":"fn","file":"price.blood"}]});
    c["coverage"] = json!({
        "traversal":{"args":["show","--callers","--all","--kind","calls","pricing.price.quote"],"exit":0,"stdout":all.to_string()},
        "outline":{"args":["map","--outline"],"exit":0,"stdout":outline.to_string()}
    });
    read(d, &c, 0);
    let mut disagree = calls();
    disagree["mode"] = json!("all");
    let mut duplicate = outline.clone();
    duplicate["outline"]
        .as_array_mut()
        .unwrap()
        .push(outline["outline"][0].clone());
    for (field, key, val) in [
        ("outline", "/skipped", json!(1)),
        ("outline", "/outline/0/file", json!("price.blood")),
        ("outline", "/outline/1/name", json!("pricing.other.quote")),
        ("outline", "/outline/0/kind", json!("test")),
        ("outline", "/outline", duplicate["outline"].clone()),
        ("traversal", "/target", json!("pricing.other.quote")),
        ("traversal", "/count", json!(1)),
        ("traversal", "", disagree),
    ] {
        let mut bad = c.clone();
        let mut answer = if field == "outline" {
            outline.clone()
        } else {
            all.clone()
        };
        *answer.pointer_mut(key).unwrap() = val;
        bad["coverage"][field]["stdout"] = json!(answer.to_string());
        read(d, &bad, 2);
    }
    for (key, val) in [
        ("/coverage/traversal/args", json!(["show"])),
        ("/coverage/outline/exit", json!(1)),
        ("/coverage/traversal/exit", json!(1)),
        ("/query/exit", json!(1)),
        ("/query/stdout", json!(r#"{"count":0,"callers":[]}"#)),
    ] {
        let mut bad = c.clone();
        *bad.pointer_mut(key).unwrap() = val;
        read(d, &bad, 2);
    }
    let mut recursive = ban();
    recursive["caller"] = json!("pricing.price.quote");
    recursive["file"] = json!("price.blood");
    let mut self_call = sample(d, recursive, empty.clone());
    self_call["coverage"] = c["coverage"].clone();
    read(d, &self_call, 2);
    sample(d, ban(), empty.clone());
    empty["truncated"] = json!(true);
    c["query"]["stdout"] = json!(empty.to_string());
    read(d, &c, 2);
}

#[test]
fn conflicting_traversal_and_impossible_line_cannot_decide() {
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    let mut c = sample(d, ban(), calls());
    let mut hit = calls();
    hit["callers"][0]["line"] = json!(99999);
    c["query"]["stdout"] = json!(hit.to_string());
    read(d, &c, 2);
    c["query"]["stdout"] = json!(calls().to_string());
    read(d, &c, 1);
    let mut full = calls();
    full["mode"] = json!("all");
    c["coverage"] = json!({"traversal":{"args":["show","--callers","--all","--kind","calls","pricing.price.quote"],"exit":0,"stdout":full.to_string()},"outline":{"args":["map","--outline"],"exit":1,"stdout":""}});
    read(d, &c, 1);
    full["callers"] = json!([]);
    full["count"] = json!(0);
    c["coverage"]["traversal"]["stdout"] = json!(full.to_string());
    read(d, &c, 2);
}
