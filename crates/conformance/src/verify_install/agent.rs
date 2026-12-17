//! Check what a new agent can discover and what it can claim from a plan alone.

use super::{Program, Runner};
use anyhow::{Result, ensure};

const MODEL: &str = "examples/pdd/model.gdd.json";

pub(super) fn check(run: &mut Runner) -> Result<()> {
    run.case("cli-version", 0, |case| {
        for program in [Program::Installed, Program::Reference] {
            let output = case.execute(program, &["--version"])?;
            ensure!(
                String::from_utf8(output.stdout)?.trim()
                    == concat!("gdd ", env!("CARGO_PKG_VERSION")),
                "CLI and release versions differ"
            );
        }
        Ok(())
    })?;
    let info = run.compare("agent-capabilities", 0, &["capabilities"])?;
    ensure!(
        info["format"] == "gdd-capabilities/1"
            && info["tool"]["version"] == env!("CARGO_PKG_VERSION")
            && info["default_model_format"] == "gdd/0.3"
            && info["commands"].as_array().is_some_and(|commands| {
                [
                    "init",
                    "graphify",
                    "guard",
                    "pdd",
                    "coverage",
                    "validate",
                    "workspace",
                ]
                .iter()
                .all(|name| commands.iter().any(|command| command == name))
            }),
        "missing agent capabilities"
    );
    let plan = run.compare(
        "pdd-needs-execution",
        2,
        &[
            "pdd",
            MODEL,
            "--scope",
            "action.match",
            "--require-evidence",
        ],
    )?;
    ensure!(
        plan["readiness"] == "PASS" && plan["evidence_gate"] == "UNKNOWN",
        "expected a ready contract without execution evidence"
    );
    let review = run.compare(
        "offline-coverage",
        2,
        &["coverage", MODEL, "--profile", "eu-cra", "--check"],
    )?;
    let profile = &info["coverage_profiles"][0];
    ensure!(
        profile["id"] == "eu-cra"
            && profile["version"] == review["version"]
            && profile["requirements"] == review["summary"]["total"]
            && review["summary"]["assessed"] == 0
            && review["assessment"] == "UNKNOWN",
        "an unreviewed catalog must stay open"
    );
    for (flag, exit) in [("--require-mapping", 0), ("--require-evidence", 2)] {
        let local = run.compare(
            &format!("local-coverage{flag}"),
            exit,
            &[
                "coverage",
                MODEL,
                "--profile",
                "examples/coverage/release.json",
                "--assessment",
                "examples/coverage/release-assessment.json",
                flag,
            ],
        )?;
        ensure!(
            local["assessment"] == "PASS"
                && local["mapping"] == "PASS"
                && local["verification"] == "UNKNOWN",
            "a mapping alone cannot establish verified behavior"
        );
    }
    Ok(())
}
