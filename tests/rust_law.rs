use gdd::coverage::law::{self, Status};
use serde_json::Value;
use std::collections::BTreeSet;
use std::{fs, process::Command};

fn gdd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gdd"))
}

fn validate_law(value: &Value) {
    static SCHEMA: std::sync::LazyLock<jsonschema::Validator> = std::sync::LazyLock::new(|| {
        let schema = serde_json::from_str(include_str!("../schemas/law.schema.json")).unwrap();
        jsonschema::draft202012::options()
            .offline()
            .build(&schema)
            .unwrap()
    });
    SCHEMA.validate(value).unwrap();
}

#[test]
fn catalog_registry_matches_public_discovery_and_section_index() {
    let output = gdd().arg("capabilities").output().unwrap();
    assert!(output.status.success());
    let info: Value = serde_json::from_slice(&output.stdout).unwrap();
    let pins: Value =
        serde_json::from_str(include_str!("../src/coverage/law-sections.json")).unwrap();
    let schema = serde_json::from_str(include_str!("../schemas/coverage.schema.json")).unwrap();
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .unwrap();
    let listed = info["coverage_profiles"].as_array().unwrap();
    assert_eq!(listed.len(), 4);
    assert_eq!(pins.as_object().unwrap().len(), listed.len());
    for (id, count) in [
        ("eu-cra", 139),
        ("eu-gdpr", 50),
        ("eu-nis2", 42),
        ("eu-ai-act", 62),
    ] {
        let law = law::find(id).unwrap();
        let profile = law.profile().unwrap();
        validator
            .validate(&serde_json::to_value(&profile).unwrap())
            .unwrap();
        let item = listed.iter().find(|r| r["id"] == id).unwrap();
        assert_eq!(item["requirements"], count);
        assert_eq!(item["celex"], law.celex());
        assert_eq!(item["archive"], law.archive());
        assert_eq!(item["source"], profile.source);
        assert_eq!(item["source_sha256"], profile.source_sha256.unwrap());
        assert_eq!(pins[id].as_object().unwrap().len(), count);
        let mut selectors = BTreeSet::new();
        for r in &profile.requirements {
            assert!(selectors.insert(r.selector.as_ref().unwrap()));
            assert_eq!(pins[id][&r.id].as_str().unwrap().len(), 64);
        }
        let assessment = tempfile::tempdir().unwrap();
        let path = assessment.path().join("review.json");
        let run = gdd()
            .args([
                "coverage",
                "examples/pdd/model.gdd.json",
                "--profile",
                id,
                "--check",
                "--assessment",
            ])
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(2));
        let report: Value = serde_json::from_slice(&run.stdout).unwrap();
        validator.validate(&report).unwrap();
        assert_eq!(report["summary"]["total"], count);
        assert_eq!(report["summary"]["assessed"], 0);
        assert_eq!(report["assessment"], "UNKNOWN");
        assert!(!path.exists());
    }
}

#[test]
fn a_reissued_source_cannot_pass_as_the_reviewed_text() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("local.xml");
    let xml = r#"<CONS.ACT><INFO.CONSLEG CONSLEG.REF="2024R2847" START.DATE="20241120"/><CONS.DOC><ARTICLE IDENTIFIER="002">Changed example.</ARTICLE></CONS.DOC></CONS.ACT>"#;
    fs::write(&file, xml).unwrap();
    let run = gdd()
        .args(["law", "check", "eu-cra", "--format", "json", "--xml"])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    validate_law(&report);
    let check = &report["checks"][0];
    assert_eq!(check["live"], false);
    assert_eq!(check["status"], "CHANGED");
    assert_eq!(check["expected_celex"], check["observed_celex"]);
    assert_eq!(check["changed"], serde_json::json!(["art.2"]));
    assert_eq!(check["unresolved"].as_array().unwrap().len(), 138);
    let show = gdd()
        .args(["law", "show", "eu-cra", "art.2", "--xml"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!show.status.success() && show.stdout.is_empty());
    assert!(String::from_utf8_lossy(&show.stderr).contains("SHA-256"));
    let fetch = gdd()
        .args(["law", "fetch", "eu-cra", "--output"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(!fetch.status.success());
    assert_eq!(fs::read_to_string(&file).unwrap(), xml);
}

#[test]
fn invalid_local_files_and_unsupported_profiles_never_look_current() {
    let law = law::find("eu-gdpr").unwrap();
    for bad in [
        "<malformed",
        "<html>Unavailable</html>",
        "<CONS.ACT><INFO.CONSLEG CONSLEG.REF='2024R2847' START.DATE='20241120'/></CONS.ACT>",
    ] {
        let check = law.check_xml(bad.as_bytes()).unwrap();
        assert_eq!(check.status, Status::Unknown);
        assert_eq!(check.exit_code(), 2);
        assert!(check.error.is_some());
    }
    assert!(law::read_xml(std::io::repeat(0)).is_err());
    for args in [
        &["law", "check", "examples/coverage/release.json"][..],
        &["law", "check", "--xml", "ignored.xml"][..],
        &["law", "show", "eu-cra", "unknown"][..],
    ] {
        let out = gdd().args(args).output().unwrap();
        assert!(!out.status.success());
    }
}

#[test]
#[ignore = "online check against the EU Publications Office and pinned XML archives"]
fn live_sources_and_a_single_modified_element() {
    for law in law::BUILTINS {
        let current = law.check_live().unwrap();
        assert_eq!(current.status, Status::Match, "{current:?}");
        let bytes = law.download().unwrap();
        let local = law.check_xml(&bytes).unwrap();
        assert!(!local.live);
        assert_eq!(local.status, Status::Match);
        assert_eq!(local.section_sha256, current.section_sha256);
        let profile = law.profile().unwrap();
        for r in &profile.requirements {
            let passage = law.show(&r.id, &bytes).unwrap();
            validate_law(&serde_json::to_value(&passage).unwrap());
            assert!(!passage.text.is_empty());
            assert_eq!(
                gdd::sha256(passage.xml.as_bytes()),
                local.section_sha256[&r.id]
            );
        }
        if law.id() == "eu-cra" {
            let id = "art.14.2.a";
            let xml = String::from_utf8(bytes).unwrap();
            let passage = law.show(id, xml.as_bytes()).unwrap();
            let changed = xml.replacen(
                &passage.xml,
                &passage.xml.replace("</NP>", "<!-- edit --></NP>"),
                1,
            );
            let report = law.check_xml(changed.as_bytes()).unwrap();
            assert_eq!(report.status, Status::Changed);
            assert_eq!(report.changed, [id]);
            assert!(report.unresolved.is_empty());
            assert!(law.show(id, changed.as_bytes()).is_err());
        }
    }
}
