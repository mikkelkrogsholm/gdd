//! Live cross-tool regression for a source checkout with the Rust quote demo.
#![cfg(unix)]
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

fn run(dir: &Path, program: &str, args: &[&str], success: bool) -> String {
    let mut command = Command::new(program);
    let home = dir.parent().unwrap();
    let mut paths = vec![
        Path::new(env!("CARGO_BIN_EXE_gdd"))
            .parent()
            .unwrap()
            .to_owned(),
    ];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    let out = command
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("WT_CONFIG_PATH", home.join("wt.toml"))
        .env("PATH", std::env::join_paths(paths).unwrap())
        .output()
        .unwrap();
    let result = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.success(),
        success,
        "{program} {args:?}\n{result}"
    );
    result
}

fn git(dir: &Path, args: &[&str]) -> String {
    run(dir, "git", args, true)
}

#[test]
#[ignore = "requires a source checkout, Worktrunk, Graphify and the quote demo Cargo dependencies"]
fn worktrunk_rechecks_after_rebase_and_stops_independent_counterexamples() {
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("repo");
    let worker = dir.path().join("worker");
    let src = "examples/agent-native/rust/src";
    let quote = format!("{src}/quote.rs");
    let tax = format!("{src}/tax.rs");
    for name in [
        "examples/guard/alignment.json",
        "examples/guard/policy.json",
        "examples/agent-native/model.gdd.json",
        "examples/agent-native/model.records.json",
        "examples/agent-native/REQUIREMENTS.md",
        "examples/agent-native/rust/Cargo.toml",
        "examples/agent-native/rust/Cargo.lock",
        "examples/agent-native/rust/src/lib.rs",
        "examples/agent-native/rust/src/main.rs",
        "examples/agent-native/rust/src/discount.rs",
        &quote,
        &tax,
        "examples/agent-native/rust/tests/acceptance.rs",
        "examples/agent-native/rust/tests/scenarios/leaf.rs",
        "examples/agent-native/rust/tests/scenarios/quote.rs",
        "examples/agent-native/rust/tests/scenarios/quote_common.rs",
    ] {
        let path = main.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(name, path).unwrap();
    }
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["config", "user.name", "Guard test"]);
    git(&main, &["config", "user.email", "guard@example.invalid"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-qm", "base"]);
    run(
        &main,
        "gdd",
        &[
            "guard",
            "install",
            "--policy",
            "examples/guard/policy.json",
            "--worktrunk",
        ],
        true,
    );
    git(&main, &["add", ".config/wt.toml"]);
    git(&main, &["commit", "-qm", "hooks"]);
    let setup = run(
        &main,
        "wt",
        &[
            "switch",
            "-y",
            "-c",
            "quote-refactor",
            "--path",
            worker.to_str().unwrap(),
        ],
        true,
    );
    assert!(setup.contains("Agent packet"), "{setup}");
    let before = git(&main, &["rev-parse", "HEAD"]);
    let merge = |ok| {
        run(
            &worker,
            "wt",
            &["merge", "--no-commit", "--no-remove", "-y", "main"],
            ok,
        )
    };
    fs::copy(
        "examples/agent-native/rust/baseline/src/tax.rs",
        worker.join(&tax),
    )
    .unwrap();
    git(&worker, &["add", &tax]);
    git(&worker, &["restore", "--source=HEAD", "--worktree", &tax]);
    let staged = run(&worker, "wt", &["hook", "pre-commit", "-y"], false);
    assert!(
        staged.contains("FAIL test.quote") && staged.contains("6 failed"),
        "{staged}"
    );
    git(&worker, &["commit", "-qm", "incorrect rounding"]);
    git(&worker, &["restore", "--worktree", &tax]);
    let behavior = merge(false);
    assert!(
        behavior.contains("FAIL test.quote")
            && behavior.contains("PASS required.edge.calls.action.quote.action.tax"),
        "{behavior}"
    );
    assert_eq!(git(&main, &["rev-parse", "HEAD"]), before);
    fs::copy(&tax, worker.join(&tax)).unwrap();
    let inline = fs::read_to_string(&quote).unwrap().replace(
        "let tax = tax(&net, tax_bps)?;",
        "let tax: BigInt = &net * tax_bps / 10_000;",
    );
    fs::write(worker.join(&quote), inline).unwrap();
    git(
        &worker,
        &["commit", "-qam", "inline equivalent calculation"],
    );
    let topology = merge(false);
    assert!(
        topology.contains("19 passed")
            && topology.contains("FAIL required.edge.calls.action.quote.action.tax"),
        "{topology}"
    );
    assert_eq!(git(&main, &["rev-parse", "HEAD"]), before);
    fs::copy(&quote, worker.join(&quote)).unwrap();
    fs::write(
        worker.join(&tax),
        format!("{}\n", fs::read_to_string(&tax).unwrap()),
    )
    .unwrap();
    git(&worker, &["commit", "-qam", "restore both contracts"]);
    let old_tip = git(&worker, &["rev-parse", "HEAD"]);
    fs::write(main.join("advance"), "new base").unwrap();
    git(&main, &["add", "advance"]);
    git(&main, &["commit", "-qm", "advance main"]);
    let result = merge(true);
    assert!(result.contains("GDD Guard PASS"), "{result}");
    let merged = git(&main, &["rev-parse", "HEAD"]);
    assert_ne!(merged, old_tip);
    let file = main.join(".git/gdd-guard-progress.json");
    let deadline = Instant::now() + Duration::from_secs(8);
    while !file.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let progress =
        || serde_json::from_slice::<serde_json::Value>(&fs::read(&file).unwrap()).unwrap();
    let status = progress();
    // The pre-merge report belongs to the worker and the previous target tip.
    assert_eq!(status["branch"], "main");
    assert_eq!(status["current"], false);
    assert_eq!(status["result"], "UNKNOWN");
    assert_eq!(status["candidate"]["commit"], merged.trim());
    run(&main, "gdd", &["guard", "check"], true);
    run(&main, "gdd", &["guard", "status", "--record"], true);
    let status = progress();
    assert_eq!(status["current"], true);
    assert_eq!(status["result"], "PASS");
    assert_eq!(status["check"]["branch"], "main");
    assert_eq!(status["check"]["candidate"]["commit"], merged.trim());
    assert_eq!(git(&main, &["status", "--porcelain"]), "");
}
