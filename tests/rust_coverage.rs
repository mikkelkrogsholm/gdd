use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const MODEL: &str = "examples/pdd/model.gdd.json";
const PROFILE: &str = "examples/coverage/release.json";

fn run(model: &str, profile: &str, assessment: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gdd"))
        .args(["coverage", model, "--profile", profile, "--assessment"])
        .arg(assessment)
        .args(args)
        .output()
        .unwrap()
}

fn report(o: Output, code: i32) -> Value {
    assert_eq!(o.status.code(), Some(code), "{o:?}");
    let data = serde_json::from_slice(&o.stdout).unwrap();
    schema(&data);
    data
}

fn schema(doc: &Value) {
    static VALIDATOR: std::sync::LazyLock<jsonschema::Validator> = std::sync::LazyLock::new(|| {
        let schema: Value =
            serde_json::from_str(include_str!("../schemas/coverage.schema.json")).unwrap();
        jsonschema::draft202012::options()
            .offline()
            .build(&schema)
            .unwrap()
    });
    if let Err(e) = VALIDATOR.validate(doc) {
        panic!(
            "Coverage schema rejected {} at {}",
            doc["format"],
            e.instance_path()
        );
    }
}

fn read(p: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
}
fn write(p: impl AsRef<Path>, data: &Value) {
    fs::write(p, serde_json::to_vec_pretty(data).unwrap()).unwrap();
}

fn prepared(path: &Path) -> Value {
    let o = run(MODEL, PROFILE, path, &["--init"]);
    assert!(o.status.success(), "{o:?}");
    let mut a = read(path);
    a["decisions"]["release.match"] = json!({
        "status":"applicable","rationale":"Both entry points compare decoded variant codes.",
        "links":[{"action":"action.match","rule":"rule.variant","postcondition":0}]
    });
    a["decisions"]["release.radio"] = json!({
        "status":"not_applicable","rationale":"No radio installer exists in this package."
    });
    write(path, &a);
    a
}

#[test]
fn the_profile_can_find_an_obligation_absent_from_the_entire_graph() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("review.json");
    let r = report(run(MODEL, PROFILE, &path, &[]), 0);
    assert_eq!(r["summary"]["total"], 2);
    assert_eq!(r["summary"]["assessed"], 0);
    assert_eq!(r["items"][0]["status"], "missing");
    assert!(!path.exists());
    report(run(MODEL, PROFILE, &path, &["--check"]), 2);
    assert!(run(MODEL, PROFILE, &path, &["--init"]).status.success());
    let first = fs::read(&path).unwrap();
    assert!(!run(MODEL, PROFILE, &path, &["--init"]).status.success());
    assert_eq!(fs::read(&path).unwrap(), first);
    let r = report(run(MODEL, PROFILE, &path, &["--check"]), 2);
    assert_eq!(r["items"][0]["status"], "undecided");
}

#[test]
fn a_decision_is_distinct_from_a_mapping_and_a_verifier_result() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("a.json");
    let mut a = prepared(&path);
    let r = report(run(MODEL, PROFILE, &path, &["--require-mapping"]), 0);
    assert_eq!(r["summary"]["assessed"], 2);
    assert_eq!(r["summary"]["applicable"], 1);
    assert_eq!(r["summary"]["excluded"], 1);
    assert_eq!(r["summary"]["mapped"], 1);
    assert_eq!(r["summary"]["verified"], 0);
    assert_eq!(r["verification"], "UNKNOWN");
    assert_eq!(r["items"][0]["checks"][0]["plan"], "check.variant");
    report(run(MODEL, PROFILE, &path, &["--require-evidence"]), 2);
    a["decisions"]["release.match"]["links"] = json!([]);
    write(&path, &a);
    report(run(MODEL, PROFILE, &path, &["--check"]), 0);
    report(run(MODEL, PROFILE, &path, &["--require-mapping"]), 2);
    for link in [
        json!({"action":"component.variant","rule":"rule.variant","postcondition":0}),
        json!({"action":"action.match","rule":"rule.fake","postcondition":0}),
        json!({"action":"action.match","rule":"rule.variant","postcondition":1}),
        json!({"source":"source.nonexistent"}),
    ] {
        a["decisions"]["release.match"]["links"] = json!([link]);
        write(&path, &a);
        report(run(MODEL, PROFILE, &path, &["--require-mapping"]), 1);
    }
}

#[test]
fn no_blank_justification_unapproved_exclusion_or_forged_evidence() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("a.json");
    let a = prepared(&path);
    for (id, decision) in [
        (
            "release.match",
            json!({"status":"not_applicable","rationale":"We prefer to skip this."}),
        ),
        (
            "release.radio",
            json!({"status":"not_applicable","rationale":"  "}),
        ),
        (
            "release.match",
            json!({"status":"applicable","rationale":""}),
        ),
    ] {
        let mut bad = a.clone();
        bad["decisions"][id] = decision;
        write(&path, &bad);
        report(run(MODEL, PROFILE, &path, &["--check"]), 1);
    }
    for (key, value) in [
        ("project_id", json!("project.other")),
        ("evidence", json!("PASS")),
    ] {
        let mut bad = a.clone();
        bad[key] = value;
        write(&path, &bad);
        assert!(!run(MODEL, PROFILE, &path, &[]).status.success());
    }
}

#[test]
fn revisions_preserve_changed_new_and_removed_duties_and_their_impact() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("a.json");
    let a = prepared(&path);
    let p = tmp.path().join("v2.json");
    let mut next = read(PROFILE);
    next["requirements"][0]["question"] = json!("What happens with a third entry point?");
    next["requirements"][1]["id"] = json!("release.new");
    write(&p, &next);
    let r = report(
        run(MODEL, p.to_str().unwrap(), &path, &["--diff", "--check"]),
        2,
    );
    assert_eq!(r["items"][0]["change"], "changed");
    assert_eq!(r["items"][0]["status"], "stale");
    assert_eq!(r["items"][1]["change"], "added");
    assert_eq!(r["removed"][0]["id"], "release.radio");
    assert_eq!(r["summary"]["assessed"], 0);
    assert_eq!(r["impact"]["roots"][0]["id"], "action.match");
    assert_eq!(read(&path), a);
    let mut stale = a;
    stale["spec_revision"] = json!(format!("sha256:{}", "0".repeat(64)));
    write(&path, &stale);
    let r = report(run(MODEL, PROFILE, &path, &["--check"]), 2);
    assert_eq!(r["summary"]["assessed"], 0);
    assert_eq!(r["items"][1]["status"], "stale");
}

#[test]
fn the_builtin_profile_enumerates_both_parts_of_annex_i_and_reports_offline() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("decisions.json");
    let profile = read("src/coverage/eu-cra.json");
    schema(&profile);
    let r = report(run(MODEL, "eu-cra", &path, &["--check"]), 2);
    assert_eq!(r["summary"]["total"], 139);
    assert_eq!(r["summary"]["assessed"], 0);
    assert_eq!(r["profile_id"], "eu-cra");
    assert_eq!(
        r["source_sha256"],
        "3b0db395cda759391a9ba9e892cd14bc59f323ec45413a5010be875e127e85f3"
    );
    let rows = r["items"].as_array().unwrap();
    let find = |id: &str| rows.iter().find(|r| r["id"] == id).unwrap();
    assert!(find("annex.i.i.1")["allow_exclusion"].is_null());
    for c in 'a'..='m' {
        assert_eq!(find(&format!("annex.i.i.2.{c}"))["allow_exclusion"], true);
    }
    for n in 1..=8 {
        assert!(find(&format!("annex.i.ii.{n}"))["allow_exclusion"].is_null());
    }
    for n in 1..=23 {
        find(&format!("art.13.{n}"));
    }
    for n in [2, 4] {
        for c in 'a'..='c' {
            find(&format!("art.14.{n}.{c}"));
        }
    }
    assert_eq!(
        rows.iter()
            .map(|r| r["selector"].as_str().unwrap())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        139
    );
    assert!(run(MODEL, "eu-cra", &path, &["--init"]).status.success());
    schema(&read(&path));
    let fresh = report(run(MODEL, "eu-cra", &path, &["--diff", "--check"]), 2);
    assert_eq!(
        fresh["profile_revision"],
        fresh["assessed_profile_revision"]
    );
    assert!(
        fresh["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["change"] == "unchanged" && i["status"] == "undecided")
    );
}

#[test]
fn source_links_do_not_manufacture_process_evidence_or_hide_other_duties() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("assessment.json");
    let profile = "examples/coverage/decisions.json";
    let model = "verification/gdd.json";
    let mut a = read("examples/coverage/decisions-assessment.json");
    schema(&read(profile));
    schema(&a);
    a["decisions"]["strict.result"]["links"] = json!([{"source":"source.decisions"}]);
    write(&path, &a);
    let r = report(run(model, profile, &path, &["--require-mapping"]), 0);
    assert_eq!(r["summary"]["mapped"], 5);
    assert_eq!(r["items"][0]["evidence"], "UNKNOWN");
    assert_eq!(r["items"][0]["checks"], json!([]));
    a["decisions"]
        .as_object_mut()
        .unwrap()
        .remove("current.result");
    write(&path, &a);
    let partial = report(run(model, profile, &path, &["--check"]), 2);
    assert_eq!(partial["summary"]["assessed"], 4);
    assert_eq!(partial["items"][1]["status"], "missing");
}

#[test]
fn a_stored_catalog_cannot_shrink_the_denominator_or_waive_a_required_item() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("assessment.json");
    let mut a = prepared(&path);
    a["profile"]["requirements"][0]["allow_exclusion"] = json!(true);
    a["decisions"]["release.match"] =
        json!({"status":"not_applicable","rationale":"Attempted waiver."});
    a["profile"]["requirements"].as_array_mut().unwrap().pop();
    a["decisions"]
        .as_object_mut()
        .unwrap()
        .remove("release.radio");
    write(&path, &a);
    let r = report(run(MODEL, PROFILE, &path, &["--check"]), 2);
    assert_eq!(r["summary"]["total"], 2);
    assert_eq!(r["summary"]["excluded"], 0);
    assert_eq!(r["items"][0]["status"], "stale");
    assert_eq!(r["items"][1]["status"], "missing");
}

#[test]
fn profile_boundaries_reject_ambiguity_and_do_not_pass_empty_verification() {
    let root = tempfile::tempdir().unwrap();
    let a = root.path().join("a.json");
    let p = root.path().join("p.json");
    let mut data = prepared(&a);
    let mut profile = read(PROFILE);
    let pstr = p.to_str().unwrap();
    for reqs in [
        json!([]),
        json!([profile["requirements"][0], profile["requirements"][0]]),
        json!([{"id":"x","reference":" ","question":"?"}]),
    ] {
        let mut bad = profile.clone();
        bad["requirements"] = reqs;
        write(&p, &bad);
        assert!(!run(MODEL, pstr, &a, &[]).status.success());
    }
    let raw = fs::read_to_string(PROFILE)
        .unwrap()
        .replace("\"version\":", "\"version\": \"2\", \"version\":");
    fs::write(&p, raw).unwrap();
    assert!(!run(MODEL, pstr, &a, &[]).status.success());
    profile["requirements"].as_array_mut().unwrap().remove(0);
    data["profile"] = profile.clone();
    data["decisions"]
        .as_object_mut()
        .unwrap()
        .remove("release.match");
    write(&p, &profile);
    write(&a, &data);
    let r = report(run(MODEL, pstr, &a, &["--check"]), 0);
    assert_eq!(r["summary"]["applicable"], 0);
    assert_eq!(r["verification"], "UNKNOWN");
    report(run(MODEL, pstr, &a, &["--require-evidence"]), 2);
}

#[test]
fn packaged_review_examples_and_cli_default_location_are_repeatable() {
    let r = report(
        run(
            MODEL,
            PROFILE,
            Path::new("examples/coverage/release-assessment.json"),
            &["--require-mapping"],
        ),
        0,
    );
    assert_eq!(r["summary"]["excluded"], 1);
    let tmp = tempfile::tempdir().unwrap();
    let root = &tmp.path().join("project");
    gdd::init_project(root, "project.demo", "Demo").unwrap();
    let cli = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(root)
            .args(["coverage", "gdd.json", "--profile", "eu-cra"])
            .args(args)
            .output()
            .unwrap()
    };
    let before = report(cli(&[]), 0);
    assert!(!root.join("coverage").exists());
    assert!(cli(&["--init"]).status.success());
    assert!(root.join("coverage/eu-cra.json").is_file());
    let after = report(cli(&["--check"]), 2);
    assert_eq!(before["spec_revision"], after["spec_revision"]);
    let text = cli(&["--format", "text"]);
    assert!(text.status.success());
    assert!(String::from_utf8_lossy(&text.stdout).contains("UNDECIDED  art.13.4"));
    assert!(!cli(&["--output", "gdd.json"]).status.success());
    assert_eq!(report(cli(&[]), 0), after);
}

#[test]
fn a_new_source_requires_review_even_when_one_question_is_worded_the_same() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a.json");
    prepared(&a);
    let p = tmp.path().join("new.json");
    let mut profile = read(PROFILE);
    profile["source"] = json!("Release handbook, revision 2");
    profile["requirements"][0]["question"] =
        json!("Does the new service endpoint also check the variant?");
    write(&p, &profile);
    let r = report(
        run(MODEL, p.to_str().unwrap(), &a, &["--check", "--diff"]),
        2,
    );
    assert_eq!(r["items"][0]["change"], "changed");
    assert_eq!(r["items"][1]["change"], "unchanged");
    assert_eq!(r["items"][1]["status"], "stale");
    let summary = run(
        MODEL,
        p.to_str().unwrap(),
        &a,
        &["--diff", "--format", "summary"],
    );
    assert!(summary.status.success());
    let text = String::from_utf8(summary.stdout).unwrap();
    assert!(text.contains("2 stale"));
    assert!(text.contains("0 added, 1 changed, 0 removed"));
    assert!(!text.contains("release.match"));
}

#[test]
fn a_real_model_edit_stales_both_claims_and_exclusions_without_changing_the_policy() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("a.json");
    prepared(&path);
    let model = tmp.path().join("model.gdd.json");
    let mut project = read(MODEL);
    project["project"]["title"] = json!("New product boundary");
    write(&model, &project);
    fs::copy("examples/pdd/records.json", tmp.path().join("records.json")).unwrap();
    let r = report(
        run(
            model.to_str().unwrap(),
            PROFILE,
            &path,
            &["--check", "--diff"],
        ),
        2,
    );
    assert_eq!(r["profile_revision"], r["assessed_profile_revision"]);
    assert_ne!(r["spec_revision"], r["assessed_spec_revision"]);
    assert_eq!(r["summary"]["assessed"], 0);
    assert_eq!(r["items"][1]["status"], "stale");
    // Replacing a single revision string cannot make unresolved history pass.
    let mut review = read(&path);
    review["spec_revision"] = r["spec_revision"].clone();
    write(&path, &review);
    let changed = report(
        run(model.to_str().unwrap(), PROFILE, &path, &["--check"]),
        2,
    );
    assert_eq!(changed["assessment"], "UNKNOWN");
    assert!(changed["notes"].to_string().contains("revision_unresolved"));
}
