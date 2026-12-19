use crate::{DisplayFormat, write_output, write_text};
use gdd::workspace::{self, Direction, Options, Reader, Slice};
use std::fmt::Write;
use std::{io, path::PathBuf, process::ExitCode};

#[derive(clap::Args)]
pub struct Source {
    /// Published directory or HTTPS base URL.
    index: String,
    /// Expected sha256:… catalog revision. Required for HTTPS.
    #[arg(long)]
    expect: Option<String>,
}

impl Source {
    fn open(&self) -> io::Result<Reader> {
        Reader::open(&self.index, self.expect.as_deref())
    }
}

#[derive(clap::Args)]
pub struct Display {
    #[arg(long, value_enum, default_value = "json")]
    format: DisplayFormat,
    #[arg(long)]
    output: Option<PathBuf>,
}

#[derive(clap::Args)]
pub struct Selection {
    #[command(flatten)]
    source: Source,
    /// Qualified graph::node identity. Repeat for multiple roots.
    #[arg(long, required = true)]
    scope: Vec<String>,
    /// Maximum distance from a root. Omit for transitive traversal.
    #[arg(long)]
    depth: Option<usize>,
    /// Cap the number of loaded node payloads.
    #[arg(long, default_value_t = 1000)]
    limit: usize,
    #[command(flatten)]
    display: Display,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Capture reviewed local repositories into a new content-addressed index.
    Build {
        manifest: PathBuf,
        #[arg(long)]
        output: PathBuf,
        /// Separate, caller-verified host contexts and file sets by member.
        #[arg(long)]
        trust: Option<PathBuf>,
    },
    /// Show repository pins, graph membership, products and gaps without loading node payloads.
    Overview {
        #[command(flatten)]
        source: Source,
    },
    /// Locate qualified IDs, symbols or paths using catalogs alone.
    Find {
        #[command(flatten)]
        source: Source,
        text: String,
        #[arg(long)]
        graph: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Browse dependency paths or any incident edge.
    Query {
        #[command(flatten)]
        args: Selection,
        #[arg(long, value_enum, default_value = "dependencies")]
        direction: Direction,
    },
    /// Find downstream consumers, products, requirements, scenarios and test plans.
    Impact(Selection),
    /// Reassess the dependency basis of selected nodes, or every action by default.
    Compare {
        before: String,
        after: String,
        #[arg(long)]
        expect_before: Option<String>,
        #[arg(long)]
        expect_after: Option<String>,
        #[arg(long)]
        scope: Vec<String>,
        #[command(flatten)]
        display: Display,
    },
}

fn overview(reader: Reader) -> io::Result<ExitCode> {
    let complete = reader.index.gaps.is_empty();
    write_output(
        None,
        &serde_json::json!({"revision":reader.revision,"complete":complete,"index":reader.index}),
    )?;
    Ok(ExitCode::from(if complete { 0 } else { 2 }))
}

fn text(slice: &Slice) -> io::Result<String> {
    let mut s = format!(
        "{} · {} · {}\n",
        slice.workspace, slice.operation, slice.revision
    );
    for (alias, member) in &slice.graphs {
        writeln!(
            s,
            "  {alias} · {} @ {} · {}",
            member.repository, member.revision, member.spec_revision
        )
        .unwrap();
        for (local, reason) in &member.omitted_records {
            writeln!(s, "  Omitted {alias}::{local} · {reason}").unwrap();
        }
        for local in &member.unspecified_dependencies {
            writeln!(
                s,
                "  Dependency completeness unspecified for {alias}::{local}"
            )
            .unwrap();
        }
    }
    for (id, p) in &slice.products {
        writeln!(s, "Product {id} · {} via {}", p.title, p.roots.join(", ")).unwrap();
    }
    let mut ordered: Vec<_> = slice.nodes.iter().collect();
    ordered.sort_by_key(|(_, hit)| hit.distance);
    for (id, hit) in ordered {
        let node = &hit.node;
        writeln!(s, "{} · {}", node.kind, slice.path(id)?.join(" → ")).unwrap();
        if let Some(b) = &node.binding {
            writeln!(
                s,
                "  {} · {} · {}",
                b.path,
                b.symbol,
                b.sha256.as_deref().unwrap_or("UNKNOWN")
            )
            .unwrap();
        }
        if node.kind == "action" {
            writeln!(
                s,
                "  Local PDD {}",
                node.evidence
                    .as_ref()
                    .map_or("UNKNOWN", |a| a.result.as_str())
            )
            .unwrap();
        }
    }
    for e in &slice.edges {
        writeln!(
            s,
            "  {} {} {} · {} · {} · {}",
            e.from, e.relation, e.to, e.basis, e.id, e.source
        )
        .unwrap();
        for (id, revision) in [(&e.from, &e.from_revision), (&e.to, &e.to_revision)] {
            if let Some(pin) = revision {
                writeln!(s, "    Pin {id} · {pin}").unwrap();
            }
        }
    }
    for gap in &slice.gaps {
        writeln!(s, "Gap · {gap}").unwrap();
    }
    for id in slice.frontier.keys() {
        writeln!(s, "Continue from {id}").unwrap();
    }
    Ok(s)
}

fn select(args: Selection, direction: Option<Direction>) -> io::Result<ExitCode> {
    let mut reader = args.source.open()?;
    let options = Options {
        direction: direction.unwrap_or(Direction::Consumers),
        limit: args.limit,
        depth: args.depth,
    };
    let slice = if direction.is_some() {
        workspace::query(&mut reader, &args.scope, options)?
    } else {
        workspace::impact(&mut reader, &args.scope, options)?
    };
    match args.display.format {
        DisplayFormat::Json => write_output(args.display.output.as_deref(), &slice.document()?)?,
        DisplayFormat::Text => write_text(args.display.output.as_deref(), &text(&slice)?)?,
    }
    Ok(ExitCode::from(if slice.complete { 0 } else { 2 }))
}

pub fn run(command: Command) -> io::Result<ExitCode> {
    match command {
        Command::Build {
            manifest,
            output,
            trust,
        } => overview(workspace::build(&manifest, &output, trust.as_deref())?),
        Command::Overview { source } => overview(source.open()?),
        Command::Find {
            source,
            text,
            graph,
            limit,
        } => {
            let search = source.open()?.find(&text, graph.as_deref(), limit)?;
            write_output(None, &search)?;
            Ok(ExitCode::from(
                if search.truncated || !search.gaps.is_empty() {
                    2
                } else {
                    0
                },
            ))
        }
        Command::Query { args, direction } => select(args, Some(direction)),
        Command::Impact(args) => select(args, None),
        Command::Compare {
            before,
            after,
            expect_before,
            expect_after,
            scope,
            display,
        } => {
            let mut left = Reader::open(&before, expect_before.as_deref())?;
            let mut right = Reader::open(&after, expect_after.as_deref())?;
            let diff = workspace::compare(&mut left, &mut right, &scope)?;
            match display.format {
                DisplayFormat::Json => write_output(display.output.as_deref(), &diff)?,
                DisplayFormat::Text => {
                    let mut s = format!("{} · {} → {}\n", diff.workspace, diff.before, diff.after);
                    for (id, c) in &diff.conclusions {
                        writeln!(
                            s,
                            "{} {id} · {} · {}",
                            c.basis,
                            c.implementation,
                            c.changed_inputs.join(", ")
                        )
                        .unwrap();
                        if c.old_products != c.new_products {
                            writeln!(
                                s,
                                "  Product roots · {:?} → {:?}",
                                c.old_products, c.new_products
                            )
                            .unwrap();
                        }
                    }
                    for gap in &diff.gaps {
                        writeln!(s, "Gap · {gap}").unwrap();
                    }
                    write_text(display.output.as_deref(), &s)?;
                }
            }
            Ok(ExitCode::from(if diff.gaps.is_empty() { 0 } else { 2 }))
        }
    }
}
