//! Present the common review questions before the full captured record.
use super::{Json, RecordDetails, Ui, Viewer, egui, show_location};
use std::sync::Arc;

impl Viewer {
    pub(super) fn workspace_overview(&mut self, ui: &mut Ui) {
        let graph = Arc::clone(&self.graph);
        ui.separator();
        if graph.nodes.iter().any(|n| n.kind == "graph") {
            ui.label("Choose a product to trace its dependencies, or open a graph to explore its records.");
        } else {
            ui.label("Select a record for its path, version and sources. Select an arrow to inspect the relationship.");
        }
        for (kind, title) in [
            ("product", "Products"),
            ("graph", "Graphs"),
            ("action", "Actions"),
            ("rule", "Requirements"),
            ("check", "Test plans"),
            ("scenario", "Scenarios"),
        ] {
            let ids: Vec<_> = graph
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.kind == kind)
                .map(|(i, _)| i)
                .collect();
            if ids.is_empty() {
                continue;
            }
            ui.add_space(6.);
            crate::design::section(ui, format!("{title} · {}", ids.len()));
            for id in ids.iter().take(6) {
                self.node_link(ui, *id);
            }
            if ids.len() > 6 {
                ui.collapsing(format!("All {title}"), |ui| {
                    for id in ids {
                        self.node_link(ui, id);
                    }
                });
            }
        }
        ui.separator();
        digest(
            ui,
            "Workspace revision",
            &graph.input.overview().snapshot.unwrap()["revision"],
        );
    }
}

fn digest(ui: &mut Ui, label: &str, value: &Json) {
    if let Some(full) = value.as_str() {
        let short = full
            .trim_start_matches("sha256:")
            .chars()
            .take(14)
            .collect::<String>();
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            if ui
                .button(egui::RichText::new(short).monospace())
                .on_hover_text(format!("{full}\nClick to copy"))
                .clicked()
            {
                ui.ctx().copy_text(full.to_owned());
            }
        });
    }
}

pub(super) fn record(ui: &mut Ui, data: &Json, details: &RecordDetails) {
    if let Some(path) = data["path"].as_array() {
        ui.separator();
        crate::design::section(ui, "Path from selection");
        for (i, id) in path.iter().enumerate() {
            let prefix = if i == 0 { "" } else { "→ " };
            ui.monospace(format!("{prefix}{}", id.as_str().unwrap_or_default()));
        }
    }
    if data["declaration"]["kind"] == "action" {
        ui.label(format!(
            "Local PDD · {}",
            data["local_pdd"]["result"].as_str().unwrap_or("UNKNOWN")
        ));
    }
    if let Some(statement) = data["declaration"]["rule"]["statement"].as_str() {
        ui.label(statement);
    }
    if let Some(method) = data["declaration"]["method"].as_str() {
        ui.label(format!("Planned method · {method}"));
    }
    if let Some(path) = data["binding"]["path"].as_str() {
        ui.separator();
        crate::design::section(ui, "Code binding");
        ui.monospace(path);
        if data["binding"]["sha256"].is_null() {
            ui.label("File unavailable");
        }
        digest(ui, "File SHA-256", &data["binding"]["sha256"]);
    }
    let member = data.get("member").unwrap_or(data);
    if let Some(repo) = member["repository"].as_str() {
        ui.separator();
        crate::design::section(ui, format!("Repository · {repo}"));
        ui.monospace(member["model"].as_str().unwrap_or_default());
        digest(ui, "Source", &member["revision"]);
        digest(ui, "Model", &member["spec_revision"]);
        digest(ui, "Records", &member["records_revision"]);
        if data.get("member").is_some() {
            show_location(ui, &details.location);
        }
        if let Some(records) = member["omitted_records"].as_object() {
            for (id, reason) in records {
                ui.label(format!(
                    "Omitted {id} · {}",
                    reason.as_str().unwrap_or_default()
                ));
            }
        }
    }
    if let Some(roots) = data["roots"].as_array() {
        crate::design::section(ui, "Entry points");
        for id in roots {
            ui.monospace(id.as_str().unwrap_or_default());
        }
    }
    if let Some(basis) = data["basis"].as_str() {
        crate::design::section(ui, format!("Basis · {basis}"));
        ui.label(data["source"].as_str().unwrap_or_default());
        if let Some(problem) = data["issue"].as_str() {
            ui.colored_label(ui.visuals().warn_fg_color, problem);
        }
    }
    ui.collapsing("Full workspace record", |ui| {
        ui.monospace(format!("{data:#}"))
    });
}
