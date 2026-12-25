//! Translate a pinned overview or a bounded slice into the existing native canvas.
use crate::model::{CapturedModel, Edge, Graph, Node, NodeInspection, RecordDetails, ViewInput};
use crate::viewer::Viewer;
use eframe::egui;
use gdd::bundle::Location;
use gdd::workspace::{self, Direction, Options, Reader, Slice};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

struct Page {
    graph: Graph,
    revision: String,
    gaps: Vec<String>,
    boundary: Vec<String>,
    products: Vec<String>,
}

fn details(value: Value) -> RecordDetails {
    RecordDetails {
        location: Location {
            file: "index.json".into(),
            pointer: String::new(),
        },
        references: vec![("Workspace record", value)],
    }
}

fn node(id: &str, kind: &str, label: &str, description: &str, value: Value) -> Node {
    Node {
        id: id.into(),
        kind: kind.into(),
        label: label.into(),
        has_label: true,
        description: description.into(),
        open_gaps: 0,
        human: None,
        inspection: NodeInspection::Other,
        search_text: format!("{id} {kind} {label} {description}").to_lowercase(),
        details: details(value),
    }
}

fn graph(
    title: &str,
    revision: &str,
    nodes: Vec<Node>,
    links: Vec<(String, String, String, String, Value)>,
) -> Result<Graph, String> {
    let project = json!({"id":title,"title":title,"workspace":true});
    let input = ViewInput::Model(Box::new(CapturedModel {
        bundle: None,
        project,
        snapshot: Some(json!({"revision":revision})),
        questions: None,
        boundaries: None,
    }));
    Graph::project(
        input,
        BTreeMap::new(),
        nodes,
        None,
        Err("Use the workspace toolbar to inspect coverage and change scope.".into()),
        |ids| {
            Ok(links
                .into_iter()
                .filter_map(|(id, from, to, relation, record)| {
                    // A frontier is a continuation, never an invented node.
                    let search_text = format!("{id} {relation} {from} {to}").to_lowercase();
                    Some(Edge {
                        id,
                        from: *ids.get(from.as_str())?,
                        to: *ids.get(to.as_str())?,
                        relation,
                        search_text,
                        details: details(record),
                    })
                })
                .collect())
        },
    )
}

fn overview(reader: &Reader) -> Result<Page, String> {
    let index = &reader.index;
    let mut nodes = vec![];
    let mut links = vec![];
    for (id, m) in &index.graphs {
        nodes.push(node(
            &format!("graph/{id}"),
            "graph",
            id,
            &format!("{} · {} · {} records", m.repository, m.title, m.nodes),
            json!(m),
        ));
    }
    for (id, p) in &index.products {
        let product = format!("product/{id}");
        nodes.push(node(&product, "product", &p.title, id, json!(p)));
        for root in &p.roots {
            if let Some((alias, _)) = root.split_once("::") {
                links.push((
                    format!("{product}/{root}"),
                    product.clone(),
                    format!("graph/{alias}"),
                    "includes".into(),
                    json!({"root":root}),
                ));
            }
        }
    }
    for c in &index.connections {
        links.push((
            format!("graphs/{}/{}", c.from, c.to),
            format!("graph/{}", c.from),
            format!("graph/{}", c.to),
            format!("{} links", c.count),
            json!(c),
        ));
    }
    Ok(Page {
        graph: graph(&index.workspace, &reader.revision, nodes, links)?,
        revision: reader.revision.clone(),
        gaps: index.gaps.clone(),
        boundary: vec![],
        products: vec![],
    })
}

fn project(slice: Slice) -> Result<Page, String> {
    let mut nodes = vec![];
    for (id, hit) in &slice.nodes {
        let n = &hit.node;
        let (alias, _) = id.split_once("::").ok_or("Expected a qualified node.")?;
        let member = slice.graphs.get(alias).ok_or("Missing member.")?;
        let label = n
            .binding
            .as_ref()
            .map_or_else(|| id.clone(), |b| format!("{alias} · {}", b.symbol));
        let description = n.declaration["description"].as_str().unwrap_or("");
        let mut item = node(
            id,
            &n.kind,
            &label,
            description,
            json!({
                "member":member,"binding":n.binding,"local_pdd":n.evidence,
                "path":slice.path(id).map_err(|e|e.to_string())?,"sources":n.sources,"declaration":n.declaration
            }),
        );
        item.details.location = Location {
            file: n.file.clone(),
            pointer: n.pointer.clone(),
        };
        nodes.push(item);
    }
    let links = slice
        .edges
        .iter()
        .map(|e| {
            (
                e.id.clone(),
                e.from.clone(),
                e.to.clone(),
                e.relation.clone(),
                json!(e),
            )
        })
        .collect();
    let title = format!("{} · {}", slice.workspace, slice.operation);
    Ok(Page {
        graph: graph(&title, &slice.revision, nodes, links)?,
        revision: slice.revision,
        gaps: slice.gaps,
        boundary: slice.frontier.into_keys().collect(),
        products: slice.products.into_keys().collect(),
    })
}

#[derive(Clone)]
enum View {
    Overview,
    Find(String),
    Member(String),
    Dependencies(Vec<String>),
    Neighbors(String),
    Impact(String),
}

impl View {
    fn load(&self, reader: &mut Reader) -> Result<Page, String> {
        let options = Options::default();
        let neighbors = Options {
            direction: Direction::All,
            depth: Some(1),
            ..options
        };
        let result = match self {
            Self::Overview => return overview(reader),
            Self::Find(text) => {
                let result = reader.find(text, None, 50).map_err(|e| e.to_string())?;
                if result.matches.is_empty() {
                    return Err("No matching ID, symbol or path.".into());
                }
                if result.truncated {
                    return Err("More than 50 matches. Refine the ID, symbol or path.".into());
                }
                let ids = result.matches.into_keys().collect::<Vec<_>>();
                workspace::query(reader, &ids, neighbors)
            }
            Self::Member(alias) => {
                let ids = reader.ids(alias).map_err(|e| e.to_string())?;
                if ids.len() > options.limit {
                    return Err(
                        "Large graph. Enter a graph::node ID or open a bounded .gddslice.".into(),
                    );
                }
                workspace::query(
                    reader,
                    &ids,
                    Options {
                        depth: Some(0),
                        ..neighbors
                    },
                )
            }
            Self::Dependencies(ids) => workspace::query(reader, ids, options),
            Self::Neighbors(id) => workspace::query(reader, std::slice::from_ref(id), neighbors),
            Self::Impact(id) => workspace::impact(reader, std::slice::from_ref(id), options),
        };
        project(result.map_err(|e| e.to_string())?)
    }
}

pub struct Workspace {
    reader: Option<Reader>,
    page: Page,
}

impl Workspace {
    pub fn load(path: &Path) -> Result<Self, String> {
        if path.is_dir() {
            let reader = Reader::open(path.to_str().ok_or("Expected a UTF-8 path.")?, None)
                .map_err(|e| e.to_string())?;
            Ok(Self {
                page: overview(&reader)?,
                reader: Some(reader),
            })
        } else {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let slice = Slice::read(&bytes).map_err(|e| e.to_string())?;
            Ok(Self {
                page: project(slice)?,
                reader: None,
            })
        }
    }

    pub fn open(self, ctx: egui::Context) -> WorkspaceViewer {
        let page = self.page;
        WorkspaceViewer {
            reader: self.reader,
            viewer: Viewer::new(page.graph, page.revision, ctx),
            gaps: page.gaps,
            boundary: page.boundary,
            products: page.products,
            history: vec![View::Overview],
            target: String::new(),
            error: None,
        }
    }
}

pub struct WorkspaceViewer {
    reader: Option<Reader>,
    viewer: Viewer,
    history: Vec<View>,
    gaps: Vec<String>,
    boundary: Vec<String>,
    products: Vec<String>,
    target: String,
    error: Option<String>,
}

impl WorkspaceViewer {
    fn show(&mut self, ui: &mut egui::Ui) {
        let mut next = None;
        let mut back = false;
        egui::Panel::top("workspace")
            .frame(
                egui::Frame::NONE
                    .fill(ui.visuals().faint_bg_color)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    crate::design::section(ui, "Workspace");
                    if let Some(reader) = &self.reader {
                        if ui
                            .add_enabled(self.history.len() > 1, egui::Button::new("Back"))
                            .clicked()
                        {
                            next = Some(self.history[self.history.len() - 2].clone());
                            back = true;
                        }
                        if ui.button("Overview").clicked() {
                            next = Some(View::Overview);
                        }
                        let input = ui.add(
                            egui::TextEdit::singleline(&mut self.target)
                                .hint_text("ID, symbol or path")
                                .margin(egui::Margin::symmetric(8, 6))
                                .desired_width(176.),
                        );
                        if ui.button("Locate").clicked()
                            || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            let term = self.target.trim();
                            next = Some(
                                if term
                                    .split_once("::")
                                    .is_some_and(|(key, _)| reader.index.graphs.contains_key(key))
                                {
                                    View::Neighbors(term.into())
                                } else {
                                    View::Find(term.into())
                                },
                            );
                        }
                        if let Some(id) = self.viewer.selected_id() {
                            if let Some(alias) = id.strip_prefix("graph/") {
                                if ui.button(format!("Open {alias}")).clicked() {
                                    next = Some(View::Member(alias.into()));
                                }
                            } else if let Some(key) = id.strip_prefix("product/") {
                                if ui.button("Trace product").clicked() {
                                    next = Some(View::Dependencies(
                                        reader.index.products[key].roots.clone(),
                                    ));
                                }
                            } else {
                                ui.monospace(id);
                                if ui.button("Neighbors").clicked() {
                                    next = Some(View::Neighbors(id.into()));
                                }
                                if ui.button("Dependencies").clicked() {
                                    next = Some(View::Dependencies(vec![id.into()]));
                                }
                                if ui.button("Impact").clicked() {
                                    next = Some(View::Impact(id.into()));
                                }
                            }
                        } else {
                            ui.weak("Select a graph, product or node to explore.");
                        }
                    } else {
                        ui.weak("Detached slice");
                    }
                    if !self.products.is_empty() {
                        ui.label(format!("Products · {}", self.products.join(", ")));
                    }
                    if !self.gaps.is_empty() || !self.boundary.is_empty() {
                        ui.menu_button(
                            format!(
                                "Partial · {} gaps · {} to explore",
                                self.gaps.len(),
                                self.boundary.len()
                            ),
                            |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(280.)
                                    .show(ui, |ui| {
                                        for gap in &self.gaps {
                                            ui.label(gap);
                                        }
                                        for id in &self.boundary {
                                            if self.reader.is_some() && ui.link(id).clicked() {
                                                next = Some(View::Neighbors(id.clone()));
                                                ui.close();
                                            } else if self.reader.is_none() {
                                                ui.monospace(id);
                                            }
                                        }
                                    });
                            },
                        );
                    }
                });
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
            });
        if let (Some(view), Some(reader)) = (next, &mut self.reader) {
            match view.load(reader) {
                Ok(page) => {
                    self.viewer = Viewer::new(page.graph, page.revision, ui.ctx().clone());
                    self.boundary = page.boundary;
                    self.gaps = page.gaps;
                    self.products = page.products;
                    self.error = None;
                    if back {
                        self.history.pop();
                    } else {
                        self.history.push(view);
                    }
                }
                Err(e) => self.error = Some(e),
            }
        }
        self.viewer.show(ui);
    }
}

impl eframe::App for WorkspaceViewer {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[test]
fn workspace_frame() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/workspace.json");
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("index");
    let mut reader = workspace::build(&root, &dir, None).unwrap();
    assert!(reader.index.gaps.is_empty(), "{:?}", reader.index.gaps);
    let id = "reports::action.render".to_string();
    let slice =
        workspace::impact(&mut reader, std::slice::from_ref(&id), Options::default()).unwrap();
    let file = tmp.path().join("result.gddslice");
    std::fs::write(&file, serde_json::to_vec(&slice).unwrap()).unwrap();
    let found = View::Find("Plan::text".into()).load(&mut reader).unwrap();
    assert!(found.graph.nodes.iter().any(|n| n.id == id));
    let page = View::Impact(id).load(&mut reader).unwrap();
    assert_eq!(
        page.graph.nodes.iter().map(|n| &n.id).collect::<Vec<_>>(),
        slice.nodes.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        page.graph
            .edges
            .iter()
            .map(|e| (
                &e.id,
                &page.graph.nodes[e.from].id,
                &page.graph.nodes[e.to].id
            ))
            .collect::<Vec<_>>(),
        slice
            .edges
            .iter()
            .map(|e| (&e.id, &e.from, &e.to))
            .collect::<Vec<_>>()
    );
    assert!(
        page.graph
            .edges
            .iter()
            .any(|e| e.id == "workspace/link.print")
    );
    for path in [dir, file] {
        let ctx = egui::Context::default();
        let mut app = Workspace::load(&path).unwrap().open(ctx.clone());
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280., 900.),
                )),
                ..Default::default()
            },
            |ui| app.show(ui),
        );
        output.textures_delta.clear();
        assert!(!output.shapes.is_empty());
    }
}
