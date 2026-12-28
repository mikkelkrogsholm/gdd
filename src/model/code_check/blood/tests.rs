use serde_json::{Value, json};

pub(super) fn assess(exit: i32, data: &Value, name: &str) -> (&'static str, &'static str) {
    let unknown = (
        "UNKNOWN",
        "Require one fresh, complete, explicitly named Blood test.",
    );
    let Some([test]) = data["choices"].as_array().map(Vec::as_slice) else {
        return unknown;
    };
    let obs = &test["observation"];
    if test["cases"] != 1
        || test["name"] != name
        || test["reason"] != "Direct"
        || test["refusal"] != ""
        || data["exit_code"] != exit
        || data["picked"] != 1
        || data["executed"] != 1
        || data["listing"] != false
        || data["refusals"] != json!([])
        || ["cached", "refused", "skipped", "omitted"]
            .iter()
            .any(|key| data[key] != 0)
        || obs["ran"] != 1
        || obs["budget_reached"] != false
    {
        return unknown;
    }
    if exit == 0
        && data["ok"] == true
        && data["passed"] == 1
        && data["failed"] == 0
        && obs["stop"] == "Complete"
    {
        ("PASS", "Named Blood test passed.")
    } else if exit == 1
        && data["ok"] == false
        && data["failed"] == 1
        && data["passed"] == 0
        && obs["stop"] == "Failed"
        && obs["detail"]
            .as_str()
            .is_some_and(|s| s.starts_with("blood failure: assert failed in "))
    {
        ("FAIL", "Named Blood assertion failed.")
    } else {
        unknown
    }
}
