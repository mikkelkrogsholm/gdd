use super::{git, invalid, policy::Policy, save};
use serde_json::{Value, json};
use std::io::{self, Write};
use std::{fs, path::Path};

/// The optional project hooks. Worktrunk prompts for their approval.
pub const WORKTRUNK: &str = include_str!("../../templates/guard/wt.toml");
const COMMIT: &str = "#!/bin/sh\nexec gdd guard check --staged\n";
const PUSH: &str = "#!/bin/sh\nexec gdd guard pre-push\n";

/// Review a host-selected policy against HEAD. Only identical hooks can
/// already exist. Never modify a shared or unrelated hooks directory.
pub fn install(path: &Path, worktrunk: bool, git_hooks: bool, replace: bool) -> io::Result<Value> {
    let dir = git::root()?;
    let config = dir.join("policy.json");
    let policy: Policy =
        serde_json::from_value(crate::input::read_ordered_json(&fs::read(path)?)?)?;
    let head = git::Candidate::capture(Some("HEAD"))?;
    let installed = policy.review(&head.materialize()?)?;
    let bytes = serde_json::to_vec_pretty(&installed)?;
    let existing = match fs::read(&config) {
        Ok(previous) if previous == bytes => true,
        Ok(_) if replace => true,
        Ok(_) => {
            return Err(invalid(
                "Another policy is installed. Review it before using --replace-policy.",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };
    let mut files = vec![];
    if worktrunk {
        files.push((Path::new(".config/wt.toml").to_owned(), WORKTRUNK, false));
    }
    if git_hooks {
        let hooks = dir.parent().unwrap().join("hooks");
        let actual = git::line(&["rev-parse", "--path-format=absolute", "--git-path", "hooks"])?;
        if Path::new(&actual) != hooks {
            return Err(invalid(
                "Custom core.hooksPath detected. Integrate Guard with your hook manager manually.",
            ));
        }
        files.push((hooks.join("pre-commit"), COMMIT, true));
        files.push((hooks.join("pre-push"), PUSH, true));
    }
    for (file, contents, _) in &files {
        let parent = file.parent().unwrap();
        if parent.is_symlink()
            || file.is_symlink()
            || (file.try_exists()? && (!file.is_file() || fs::read(file)? != contents.as_bytes()))
        {
            return Err(invalid(format!(
                "Refusing to overwrite {}. Merge the hook commands manually.",
                file.display()
            )));
        }
    }
    if git::Candidate::capture(Some("HEAD"))? != head {
        return Err(invalid("HEAD changed during Guard installation."));
    }
    if existing {
        save(&config, &bytes)?;
    } else {
        fs::create_dir_all(&dir)?;
        fs::File::create_new(&config)?.write_all(&bytes)?;
    }
    for (file, contents, executable) in &files {
        if !file.try_exists()? {
            fs::create_dir_all(file.parent().unwrap())?;
            fs::File::create_new(file)?.write_all(contents.as_bytes())?;
        }
        #[cfg(unix)]
        if *executable {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(file, fs::Permissions::from_mode(0o755))?;
        }
    }
    let mut result = json!({"format":"gdd-guard-install/0.1","policy":config,"policy_revision":crate::sha256(&bytes),
        "spec_revision":installed.spec_revision, "reviewed":head, "hooks":files.iter().map(|(p,_,_)|p).collect::<Vec<_>>()});
    if let Some(packages) = &installed.policy.packages {
        result["implementation"] = json!(packages.implementation);
        result["binding_revision"] = json!(installed.binding_revision);
    }
    Ok(result)
}
