use crate::{cli_path, write_output};
use gdd::code_check::blood;
use gdd::code_check::{
    CodeCheckOptions, PackageCheckOptions, PythonRuntime, check_code, check_packages,
};
use gdd::observation::{PYTHON_PROFILE, RUST_PROFILE};
use gdd::rust_packages;

const BLOOD_INPUTS: &str = "Select one targeted rule with a pinned gdd-blood-policy/0.1 JSON contract (typecheck, test or ban_direct_call) and an approved capture.";
const BLOOD_LIMITS: &str = "Blood 0.0.25 through 0.0.30 only. Each ban covers a direct static function edge only. PASS requires distinct functions in one package, an unskipped outline and agreeing direct and full caller reports.";
const BLOOD_WORKFLOW:&str="On a trusted isolated host only, capture-blood can execute project code. Keep the output outside the frozen package.
gdd capture-blood MODEL --compiler /absolute/path/to/blood --root PACKAGE --implementation implementation.app --scope rule.price --output capture.json
gdd check-code MODEL --profile blood/0.1 --root PACKAGE --implementation implementation.app --scope rule.price --capture capture.json";
use serde_json::{Value, json};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const PYTHON_INPUTS: &str = "\
Bind files under one import root to components. Use direct or transitive bans
on static imports in rule.constraint. Omit --scope to check every constraint.";
const PYTHON_LIMITS: &str = "\
Transitive paths join by component, even across files. The observer never
runs an interpreter or project code. Static imports cannot
establish runtime behavior.";
const RUST_INPUTS: &str = "\
Bind each workspace member's root-relative Cargo.toml to one component using
a whole-document selector. Pin a gdd-package-policy/0.1 contract on a blocking,
targeted GDD 0.3 rule for a direct or transitive ban on declares_package.";
const RUST_LIMITS: &str = "\
Only normal, unconditional, non-optional workspace path dependencies count.
Transitive paths must join on the same package.
Declarations cannot establish imports, runtime calls, dynamic dispatch, trait
selection or the resolved dependency set of a build.";

pub const ALTERNATIVES: [&str; 3] = [
    "Map external observations with gdd graphify align MODEL --observations DIR --mapping FILE.",
    "Use gdd guard check to enforce an installed, reviewed Guard policy on a Git candidate.",
    "Inspect behavior contracts with gdd pdd. Have the host run independent tests such as cargo test.",
];

fn capture_help() -> String {
    format!(
        "On a trusted frozen host, collect and seal in one step.\n\
         gdd capture-cargo --root . --cargo /absolute/path/to/cargo --output capture.json\n\
         External import requires the host to attest metadata freshness.\n\
         cargo metadata {} > meta.json\n\
         gdd capture-cargo --root . --metadata meta.json --cargo-version \"$(cargo --version)\" --output capture.json\n\
         Review and pin the capture independently before passing it to --capture.\n\
         It contains absolute paths, raw metadata and hashes of the workspace Cargo.lock\n\
         and Cargo.toml files. A digest alone cannot authenticate the metadata.",
        rust_packages::OPTIONS.join(" ")
    )
}

fn check_help() -> String {
    format!(
        "{PYTHON_PROFILE}\n{PYTHON_INPUTS}\n{PYTHON_LIMITS}\n\
         Target JSON supplies impl, version, platform, builtin_names and frozen_names.\n\
         Supported CPython grammars are 3.11, 3.12, 3.13 and 3.14.\n\n\
         {RUST_PROFILE}\n{RUST_INPUTS}\n{RUST_LIMITS}\n\n{}\n\
         gdd check-code MODEL --root . --implementation implementation.app --profile {RUST_PROFILE} --scope rule.boundary --capture capture.json\n\n\
         {}\n{BLOOD_INPUTS}\n{BLOOD_LIMITS}\n{BLOOD_WORKFLOW}\n\n\
         Unsupported questions return UNKNOWN. Missing evidence cannot clear a ban.\n\
         A report grants no approval.\n{}",
        capture_help(),
        blood::PROFILE,
        ALTERNATIVES.join("\n")
    )
}

#[derive(clap::Args)]
#[command(after_help = capture_help())]
pub struct CaptureArgs {
    /// Frozen Cargo workspace root containing Cargo.toml and Cargo.lock.
    #[arg(long)]
    root: PathBuf,
    /// Absolute Cargo executable. Check the inventory before and after collection.
    #[arg(long,conflicts_with_all=["metadata","cargo_version"],required_unless_present="metadata")]
    cargo: Option<PathBuf>,
    /// Independently trusted metadata. The host must attest that its inventory stayed frozen.
    #[arg(long, requires = "cargo_version")]
    metadata: Option<PathBuf>,
    /// Output of cargo --version from the same host.
    #[arg(long, requires = "metadata")]
    cargo_version: Option<String>,
    /// New capture file. Existing files are preserved.
    #[arg(long)]
    output: PathBuf,
}

pub fn capture(args: CaptureArgs) -> io::Result<()> {
    let root = cli_path(args.root);
    let bytes=match (args.cargo,args.metadata,args.cargo_version) {
        (Some(cargo),None,None)=>rust_packages::collect(&root,&cargo),
        (None,Some(meta),Some(version))=>{
            eprintln!("External Cargo metadata requires independent host approval. GDD cannot check changes before import.");
            rust_packages::prepare(&root,&version,&fs::read(cli_path(meta))?)
        }
        _=>return Err(io::Error::other("Choose one Cargo capture method."))
    }
    .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))?;
    fs::File::create_new(cli_path(args.output))?.write_all(&bytes)
}

#[derive(clap::Args)]
#[command(args_override_self = true, after_help = check_help())]
pub struct Args {
    /// GDD model file.
    #[arg(allow_negative_numbers = true)]
    path: PathBuf,
    /// Python import root, Cargo workspace or frozen Blood package.
    #[arg(long, allow_negative_numbers = true)]
    root: PathBuf,
    /// Implementation ID for the reviewed code bindings.
    #[arg(long, allow_negative_numbers = true)]
    implementation: String,
    /// Select a built-in observer. An unsupported profile returns UNKNOWN.
    #[arg(long, allow_negative_numbers = true)]
    profile: String,
    /// Override the shipped CPython 3.11.15 Linux aarch64 target with a JSON descriptor.
    #[arg(long, allow_negative_numbers = true)]
    python_runtime: Option<PathBuf>,
    /// Approved capture from capture-cargo or capture-blood. Required for Rust and Blood.
    #[arg(long, allow_negative_numbers = true)]
    capture: Option<PathBuf>,
    /// Additional binding records if the model does not declare them.
    #[arg(long, allow_negative_numbers = true)]
    records: Option<PathBuf>,
    /// Architecture rule ID. Repeat to select more rules. Required for Rust and Blood.
    #[arg(long, allow_negative_numbers = true)]
    scope: Vec<String>,
    /// Exclude Python sources matching this pattern.
    #[arg(long, allow_negative_numbers = true)]
    exclude: Vec<String>,
    /// Write the report to a new file.
    #[arg(long, allow_negative_numbers = true)]
    output: Option<PathBuf>,
}

#[derive(clap::Args)]
#[command(after_help=BLOOD_WORKFLOW)]
pub struct BloodArgs {
    path: PathBuf,
    #[arg(long)]
    root: PathBuf,
    #[arg(long)]
    implementation: String,
    #[arg(long)]
    scope: String,
    /// Absolute executable matching the SHA-256 pin in the reviewed policy.
    #[arg(long)]
    compiler: PathBuf,
    /// New capture outside the frozen package.
    #[arg(long)]
    output: PathBuf,
}
pub fn capture_blood(args: BloodArgs) -> io::Result<()> {
    let output = std::path::absolute(args.output)?;
    let parent = output
        .parent()
        .ok_or_else(|| io::Error::other("Expected an output file."))?
        .canonicalize()?;
    if parent.starts_with(args.root.canonicalize()?) || output.try_exists()? {
        return Err(io::Error::other(
            "Choose a new capture outside the package.",
        ));
    }
    let report = blood::capture(
        &args.path,
        &args.root,
        &args.implementation,
        &args.scope,
        &args.compiler,
    )?;
    fs::File::create_new(output)?.write_all(&serde_json::to_vec_pretty(&report)?)
}

pub fn capabilities() -> Value {
    let mut profiles = json!([{
        "command": "check-code",
        "profile": PYTHON_PROFILE,
        "language": "python",
        "scope": "rule",
        "required_options": ["--root", "--implementation", "--profile"],
        "incompatible_options": ["--capture"],
        "inputs": PYTHON_INPUTS,
        "limits": PYTHON_LIMITS,
        "executes_project_code": false,
        "default_runtime": {
            "impl": "cpython",
            "version": "3.11.15",
            "platform": "linux",
            "architecture": "aarch64"
        },
        "runtime_option": "--python-runtime",
        "supported_grammars": ["3.11", "3.12", "3.13", "3.14"]
    }, {
        "command": "check-code",
        "profile": RUST_PROFILE,
        "language": "rust",
        "scope": "rule",
        "required_options": ["--root", "--implementation", "--profile", "--scope", "--capture"],
        "incompatible_options": ["--python-runtime", "--exclude"],
        "inputs": RUST_INPUTS,
        "limits": RUST_LIMITS,
        "executes_project_code": false,
        "executes_cargo": false,
        "capture_methods":["--cargo","--metadata --cargo-version"],
        "capture_option": "--capture",
        "capture_command": "capture-cargo",
        "capture_format": rust_packages::FORMAT,
        "cargo_metadata_options": rust_packages::OPTIONS,
        "capture_workflow": capture_help()
    }, {
        "command":"check-code","profile":blood::PROFILE,"language":"blood","scope":"rule",
        "questions":["typecheck","test","ban_direct_call"],"required_options":["--root","--implementation","--profile","--scope","--capture"],
        "incompatible_options":["--python-runtime","--exclude","--records"],
        "toolchains":blood::TOOLCHAINS,"inputs":BLOOD_INPUTS,"limits":BLOOD_LIMITS,"executes_project_code":false,
        "capture_option":"--capture","capture_command":"capture-blood","capture_format":blood::FORMAT,
        "capture_workflow":BLOOD_WORKFLOW
    }]);
    for observer in profiles.as_array_mut().expect("observer list") {
        let profile = observer["profile"].as_str().expect("observer ID");
        let ban = gdd::observation::ban_profile(profile).expect("registered ban");
        observer["relation"] = json!(ban.relation);
        observer["traversal_unit"] = json!(ban.traversal_unit);
        observer["reach"] = json!(ban.reach);
    }
    profiles
}

// A rejected request has no observation, runtime or capture revision.
fn unavailable(args: &Args, code: &str, reason: &str) -> Value {
    json!({
        "profile":args.profile, "implementation":args.implementation, "scope":args.scope,
        "result":"UNKNOWN", "checks":[{
            "check_id":"code.inputs", "dimension":"integration", "result":"UNKNOWN",
            "scope":args.scope, "reason":reason,
            "diagnostics":[{"code":code, "severity":"warning", "message":reason}]
        }]
    })
}

pub fn run(args: Args) -> io::Result<ExitCode> {
    let path = cli_path(args.path.clone());
    let root = cli_path(args.root.clone());
    let records = args.records.clone().map(cli_path);
    let invalid = |message| io::Error::new(io::ErrorKind::InvalidInput, message);
    let report = match args.profile.as_str() {
        PYTHON_PROFILE => {
            if args.capture.is_some() {
                return Err(invalid("--capture requires the Rust or Blood profile."));
            }
            let runtime = match args.python_runtime {
                Some(path) => PythonRuntime::from_json(&fs::read(cli_path(path))?)?,
                None => PythonRuntime::reference()?,
            };
            check_code(
                &path,
                CodeCheckOptions {
                    root: &root,
                    implementation: &args.implementation,
                    profile: &args.profile,
                    records: records.as_deref(),
                    scope: &args.scope,
                    exclude: &args.exclude,
                    runtime: &runtime,
                },
            )?
        }
        blood::PROFILE => {
            if args.python_runtime.is_some() || !args.exclude.is_empty() || records.is_some() {
                return Err(invalid(
                    "Blood uses only its pinned contract and complete package.",
                ));
            }
            match (args.scope.as_slice(), args.capture.as_ref()) {
                ([rule], Some(file)) => fs::read(file)
                    .and_then(|bytes| {
                        blood::assess(&path, &root, &args.implementation, rule, &bytes)
                    })
                    .unwrap_or_else(|e| {
                        unavailable(&args, "CODE_INPUT_UNAVAILABLE", &e.to_string())
                    }),
                _ => unavailable(
                    &args,
                    "CODE_SCOPE_UNRESOLVED",
                    "Select one Blood rule and its approved capture.",
                ),
            }
        }
        RUST_PROFILE => {
            if args.python_runtime.is_some() || !args.exclude.is_empty() {
                return Err(invalid(
                    "--python-runtime and --exclude are Python-only options.",
                ));
            }
            let capture = args
                .capture
                .as_ref()
                .ok_or_else(|| "Select an approved Cargo capture with --capture.".to_owned())
                .and_then(|path| {
                    fs::read(path).map_err(|error| {
                        format!("Cannot read --capture {} ({error}).", path.display())
                    })
                });
            match capture {
                Ok(bytes) => check_packages(
                    &path,
                    PackageCheckOptions {
                        root: &root,
                        implementation: &args.implementation,
                        records: records.as_deref(),
                        scope: &args.scope,
                        capture: &bytes,
                    },
                )?,
                Err(error) => unavailable(&args, "CODE_INPUT_UNAVAILABLE", &error),
            }
        }
        _ => unavailable(
            &args,
            "CODE_PROFILE_UNSUPPORTED",
            &format!(
                "Unsupported code observer profile '{}'. See gdd capabilities.",
                args.profile
            ),
        ),
    };
    write_output(args.output.map(cli_path).as_deref(), &report)?;
    let code = match report["result"].as_str() {
        Some("PASS") => 0,
        Some("FAIL") => 1,
        _ => 2,
    };
    Ok(ExitCode::from(code))
}
