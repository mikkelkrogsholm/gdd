//! Opt-in publication experiment with independent Git object databases.
use gdd::workspace::{self, Options, Reader};
use serde_json::json;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(repo: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(name);
        }
    }
    let output = cmd
        .current_dir(repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", repo.join(".unused"))
        .env("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z")
        .args([
            "-c",
            "user.name=Workspace fixture",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
#[ignore = "creates 500 small local Git repositories and deletes them after the run"]
fn five_hundred_repositories() {
    const COUNT: usize = 500;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let repos = root.join("repos");
    let mut manifest = json!({"format":workspace::FORMAT,"id":"workspace.scale","repositories":{},
        "graphs":{},"products":{},"links":[]});
    let mut commits = BTreeSet::new();
    let mut chain = Vec::new();
    for i in 0..COUNT {
        let key = format!("repo{i:03}");
        let dir = repos.join(&key);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "--quiet", "--template="]);
        fs::write(
            dir.join("model.gdd.json"),
            include_bytes!("../examples/pdd/model.gdd.json"),
        )
        .unwrap();
        fs::write(
            dir.join("records.json"),
            include_bytes!("../examples/pdd/records.json"),
        )
        .unwrap();
        fs::write(
            dir.join("service.rs"),
            format!("pub fn matches_{i}(a:u8,b:u8)->bool{{a==b}}\n"),
        )
        .unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", &key]);
        let sha = git(&dir, &["rev-parse", "HEAD"]);
        assert!(commits.insert(sha.clone()));
        manifest["repositories"][&key] = json!({"path":format!("repos/{key}"),"revision":sha});
        manifest["graphs"][&key] = json!({"repository":key,"model":"model.gdd.json",
            "bindings":{"action.match":{"path":"service.rs","symbol":format!("matches_{i}")}}});
        let id = format!("{key}::action.match");
        if i % 100 == 0 {
            manifest["products"][format!("product.p{i}")] =
                json!({"title":format!("Product {i}"),"roots":[id]});
        }
        if let Some(previous) = chain.last() {
            manifest["links"].as_array_mut().unwrap().push(json!({
                "id":format!("link.e{i}"),"from":previous,"to":id,"relation":"depends_on","basis":"declared",
                "source":"Synthetic linear dependency for the scale control"
            }));
        }
        chain.push(id);
    }
    let registry = root.join("registry.json");
    fs::write(&registry, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let index = root.join("index");
    let result = workspace::build(&registry, &index, None).unwrap();
    assert!(result.index.gaps.is_empty(), "{:?}", result.index.gaps);
    assert_eq!(result.index.graphs.len(), COUNT);
    for (alias, m) in &result.index.graphs {
        assert_eq!(manifest["repositories"][alias]["revision"], m.revision);
        assert!(
            m.omitted_records.is_empty(),
            "{alias} omitted {:?}",
            m.omitted_records
        );
    }
    fs::remove_dir_all(repos).unwrap();
    let mut reader = Reader::open(index.to_str().unwrap(), Some(&result.revision)).unwrap();
    let prefix = workspace::query(
        &mut reader,
        &chain[..1],
        Options {
            depth: Some(1),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(prefix.frontier.keys().collect::<Vec<_>>(), [&chain[2]]);
    assert_eq!(reader.loaded(), (2, 2));
    // The old 300-repository budget must expose the remaining frontier.
    let tail = &chain[COUNT - 1..];
    let partial = workspace::impact(
        &mut reader,
        tail,
        Options {
            limit: 2000,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!partial.complete);
    assert_eq!(partial.nodes.len(), 2000);
    assert!(partial.gaps.is_empty());
    assert!(!partial.frontier.is_empty());
    // One action, one rule, two scenarios and one check per repository.
    let full = workspace::impact(
        &mut reader,
        tail,
        Options {
            limit: 5 * COUNT,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(full.complete, "{:?} {:?}", full.gaps, full.frontier);
    assert_eq!(full.nodes.len(), 5 * COUNT);
    assert_eq!(
        full.path(&chain[0]).unwrap(),
        chain.into_iter().rev().collect::<Vec<_>>()
    );
    assert_eq!(
        (
            full.products.len(),
            full.requirements.len(),
            full.scenarios.len(),
            full.checks.len()
        ),
        (5, COUNT, 2 * COUNT, COUNT)
    );
    println!(
        "{}",
        json!({"revision":result.revision,"distinct_commits":commits.len(),
        "one_hop_nodes":prefix.nodes.len(),"one_hop_catalogs":prefix.graphs.len(),
        "impact_nodes":full.nodes.len(),"products":full.products.len(),"requirements":full.requirements.len(),
        "scenarios":full.scenarios.len(),"checks":full.checks.len()})
    );
}
