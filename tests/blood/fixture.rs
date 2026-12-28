use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

pub const NAME: &str = "pricing.price_is_correct";
pub fn ban() -> Value {
    json!({"kind":"ban_direct_call","caller":"pricing.total","file":"main.blood","callee":"pricing.price.quote"})
}
pub fn calls() -> Value {
    json!({"mode":"direct","edges":"calls","target":"pricing.price.quote","binding":"pricing.price.quote","count":1,"callers":[{"name":"pricing.total","binding":"pricing.total","kind":"fn","file":"main.blood","line":15,"depth":1}]})
}
pub fn price(d: &Path, value: u32) {
    fs::write(
        d.join("pricing/price.blood"),
        format!("namespace pricing.price\npub fn quote() -> u64 {{ {value} }}\n"),
    )
    .unwrap();
}

pub fn setup(d: &Path, q: Value, digest: &str) {
    let root = d.join("pricing");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("package.blood"), include_str!("package.blood")).unwrap();
    fs::write(root.join("main.blood"), include_str!("main.blood")).unwrap();
    price(d, 42);
    let mut m: Value = serde_json::from_str(include_str!(
        "../../verification/architecture/layers/gdd.json"
    ))
    .unwrap();
    m.as_object_mut().unwrap().remove("record_files");
    let policy=json!({"format":"gdd-blood-policy/0.1","implementation":"implementation.app","compiler_sha256":digest,"query":q}).to_string();
    m["sources"]["source.policy"]["uri"] = json!("policy.json");
    m["sources"]["source.policy"]["revision"]["sha256"] = json!(gdd::sha256(policy.as_bytes()));
    fs::write(d.join("policy.json"), policy).unwrap();
    fs::write(d.join("model.json"), m.to_string()).unwrap();
}

pub fn sample(d: &Path, q: Value, data: Value) -> Value {
    let digest = "a".repeat(64);
    setup(d, q.clone(), &digest);
    let revision = gdd::bundle::load_model_only(&d.join("model.json"))
        .snapshot()
        .unwrap()
        .revision
        .clone();
    let code = gdd::host::snapshot_code(
        &d.join("pricing"),
        &["main.blood", "price.blood", "package.blood"],
    )
    .unwrap();
    let args = if q["kind"] == "test" {
        json!(["test", "-k", NAME])
    } else {
        json!([
            "show",
            "--callers",
            "--kind",
            "calls",
            "pricing.price.quote"
        ])
    };
    let check = json!({"stage":"check","ok":true,"head":digest,"evaluated":digest,"packages":["pricing"],"diagnostics":[]});
    json!({"format":"gdd-blood-capture/0.1","version":"blood 0.0.25 (#39b35b9a, store vintage #e480e909)","rule":"rule.headless","implementation":"implementation.app","compiler_sha256":digest,"spec_revision":revision,"code_revision":code.revision,"check":{"args":["check"],"exit":0,"stdout":check.to_string()},"query":{"args":args,"exit":0,"stdout":data.to_string()}})
}

pub fn command(d: &Path, verb: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gdd"));
    cmd.current_dir(d).args([
        verb,
        "model.json",
        "--implementation",
        "implementation.app",
        "--scope",
        "rule.headless",
        "--root",
        "pricing",
    ]);
    cmd
}

pub fn read(d: &Path, c: &Value, expected: i32) -> Value {
    fs::write(d.join("capture.json"), c.to_string()).unwrap();
    let out = command(d, "check-code")
        .env("PATH", d)
        .args(["--profile", "blood/0.1", "--capture", "capture.json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(expected), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["result"], ["PASS", "FAIL", "UNKNOWN"][expected as usize]);
    v
}

pub fn named() -> Value {
    json!({"head":"a".repeat(64),"evaluated":"a".repeat(64),"exit_code":0,"ok":true,"passed":1,"failed":0,"picked":1,"executed":1,"listing":false,"refusals":[],"cached":0,"skipped":0,"omitted":0,"refused":0,"choices":[{"cases":1,"name":NAME,"reason":"Direct","refusal":"","observation":{"ran":1,"budget_reached":false,"stop":"Complete"}}]})
}
