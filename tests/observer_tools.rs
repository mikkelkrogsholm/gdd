//! Optional host controls. Use only disposable local fixtures and trusted tools.
use std::{collections::BTreeMap, fs, process::Command};

#[test]
#[ignore = "trusted CPython 3.12"]
fn cpython_static_import_oracle() {
    use gdd::python_imports::{PythonVersion, analyze_imports_for_version};
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("api.py");
    let bindings = BTreeMap::from([
        ("api.py".into(), "api".into()),
        ("store.py".into(), "store".into()),
    ]);
    for body in [
        "if False:\n    import store as data",
        "pass",
        "def f():\n    import store",
    ] {
        fs::write(&file, body).unwrap();
        let out = Command::new("python3")
            .args(["-I", "-S", "-m", "ast"])
            .arg(&file)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let expected = String::from_utf8(out.stdout)
            .unwrap()
            .matches("alias(name='store'")
            .count();
        assert_eq!(expected, usize::from(body != "pass"));
        let src = BTreeMap::from([
            ("api.py".into(), body.as_bytes().to_vec()),
            ("store.py".into(), b"pass".to_vec()),
        ]);
        let result =
            analyze_imports_for_version(&src, &bindings, &Default::default(), PythonVersion::PY312);
        assert_eq!(result["diagnostics"], serde_json::json!([]));
        assert_eq!(result["edges"].as_array().unwrap().len(), expected);
    }
}

#[test]
#[ignore = "trusted local Cargo"]
fn collected_cargo_tracks_real_dependency_changes() {
    use gdd::rust_packages::observe;
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    let cargo = env!("CARGO");
    let run = |args: &[&str]| {
        let out = Command::new(cargo)
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['app','store']\nresolver='3'",
    )
    .unwrap();
    for name in ["app", "store"] {
        fs::create_dir_all(root.join(name).join("src")).unwrap();
        fs::write(root.join(name).join("src/lib.rs"), "").unwrap();
        fs::write(
            root.join(name).join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='1.0.0'\nedition='2024'\n"),
        )
        .unwrap();
    }
    let file = root.join("app/Cargo.toml");
    let clean = fs::read_to_string(&file).unwrap();
    let mut previous: Option<Vec<u8>> = None;
    for enabled in [false, true, false] {
        let dep = if enabled {
            "[dependencies]\nrepo={package='store',path='../store'}"
        } else {
            ""
        };
        fs::write(&file, format!("{clean}{dep}")).unwrap();
        run(&["generate-lockfile", "--offline"]);
        let tree = run(&[
            "tree",
            "--offline",
            "--locked",
            "--edges",
            "normal",
            "--prefix",
            "none",
            "-p",
            "app",
        ]);
        assert_eq!(
            tree.lines().any(|line| line.starts_with("store v")),
            enabled
        );
        if let Some(old) = previous {
            assert!(observe(root, "implementation.app", &old).is_err());
        }
        let capture = root.join("capture.json");
        let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(root)
            .args([
                "capture-cargo",
                "--root",
                ".",
                "--cargo",
                cargo,
                "--output",
                "capture.json",
            ])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let bytes = fs::read(&capture).unwrap();
        fs::remove_file(capture).unwrap();
        let graph = observe(root, "implementation.app", &bytes).unwrap().capture;
        assert!(graph.coverage.complete);
        assert_eq!(graph.facts.len(), usize::from(enabled));
        previous = Some(bytes);
    }
}
