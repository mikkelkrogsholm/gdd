use super::{Json, invalid, io, json};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Contract {
    format: String,
    pub plan_revision: String,
    #[serde(default)]
    pub runner: Runner,
    #[serde(default)]
    pub codex_transport: CodexTransport,
    pub queue: Vec<Item>,
    pub limits: Limits,
    pub agents: BTreeMap<String, Agent>,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Runner {
    #[default]
    Docker,
    Codex,
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum CodexTransport {
    #[default]
    Exec,
    AppServer,
    AppServerFiles,
}

impl CodexTransport {
    pub(super) fn app_server(self) -> bool {
        self != Self::Exec
    }

    pub(super) fn file_tools(self) -> bool {
        self == Self::AppServerFiles
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FileScope {
    pub read: BTreeSet<String>,
    pub write: BTreeSet<String>,
}

impl FileScope {
    pub(super) fn from_item(item: &Json) -> io::Result<Self> {
        let paths = |field: &str| {
            serde_json::from_value(item["brief"][field].clone()).map_err(io::Error::from)
        };
        Ok(Self {
            read: paths("read_resources")?,
            write: paths("write_resources")?,
        })
    }

    pub(super) fn readable(&self, path: &str) -> bool {
        self.read.contains(path) || self.write.contains(path)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Item {
    pub package: String,
    pub agent: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Limits {
    pub total_tokens: u64,
    pub tokens_per_attempt: u64,
    pub max_attempts: usize,
    pub max_parallel: usize,
    pub max_iterations: u32,
    pub total_seconds: u64,
    pub attempt_seconds: u64,
    pub brief_bytes: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Agent {
    pub model: Option<String>,
    pub instruction: String,
    pub harness: Option<CodexHarness>,
    #[serde(default)]
    pub thinking_budget: Option<ThinkingBudget>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub sub_agents: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CodexHarness {
    #[serde(rename = "type")]
    kind: HarnessKind,
    pub model: Option<String>,
    pub effort: Option<ThinkingBudget>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum HarnessKind {
    Codex,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum ThinkingBudget {
    Minimal,
    Low,
    Medium,
    High,
    XHigh,
    Max,
}

fn codex_model(model: &str) -> bool {
    model.starts_with(|c: char| c.is_ascii_alphanumeric())
        && model
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))
}

impl Agent {
    pub(super) fn mode(&self, runner: Runner) -> &'static str {
        match runner {
            Runner::Codex => "codex",
            Runner::Docker if self.harness.is_some() => "docker-codex",
            Runner::Docker => "docker-native",
        }
    }

    pub(super) fn execution(&self, runner: Runner, transport: CodexTransport) -> Json {
        let mode = self.mode(runner);
        let mut execution = json!({
            "runner":runner, "mode":mode,
            "harness":self.harness,
            "model":self.harness.as_ref().map_or(self.model.as_deref(), |h| h.model.as_deref()),
            "effort":self.harness.as_ref().map_or(self.thinking_budget, |h| h.effort),
            "token_enforcement":if mode == "docker-native" { "docker-run-budget" } else { "codex-rollout-budget" },
            "hard_token_limit": false
        });
        if mode != "docker-native" {
            execution["codex_transport"] = json!(transport);
            if transport.app_server() {
                execution["token_enforcement"] = json!("codex-observed-gross-interrupt");
            }
            if transport.file_tools() {
                execution["workspace_access"] = json!("package-file-tools");
                execution["worker_shell"] = json!(false);
            }
        }
        execution
    }
}

impl Contract {
    pub(super) fn uses_codex(&self) -> bool {
        matches!(self.runner, Runner::Codex)
            || self
                .queue
                .iter()
                .any(|entry| self.agents[&entry.agent].harness.is_some())
    }

    pub(super) fn execution(&self) -> serde_json::Map<String, Json> {
        self.agents
            .iter()
            .map(|(name, agent)| {
                (
                    name.clone(),
                    agent.execution(self.runner, self.codex_transport),
                )
            })
            .collect()
    }

    pub fn read(data: &Json, plan: &Json) -> io::Result<Self> {
        let spec: Self = serde_json::from_value(data.clone())?;
        if spec.format != "gdd-focus/0.1" || plan["revision"] != spec.plan_revision {
            return Err(invalid(
                "Expected gdd-focus/0.1 and the exact frozen plan revision.",
            ));
        }
        let l = &spec.limits;
        if l.tokens_per_attempt == 0
            || l.tokens_per_attempt > l.total_tokens
            || l.max_attempts == 0
            || !(1..=16).contains(&l.max_parallel)
            || l.max_iterations == 0
            || l.attempt_seconds == 0
            || l.attempt_seconds > l.total_seconds
            || l.brief_bytes == 0
        {
            return Err(invalid(
                "Supply positive limits, 1..16 workers and an attempt within the shared allowance.",
            ));
        }
        let mut selected = BTreeSet::new();
        let packets = plan["packages"].as_array().expect("verified plan");
        for packet in packets {
            for field in ["read_resources", "write_resources"] {
                for resource in packet[field].as_array().into_iter().flatten() {
                    let name = resource.as_str().expect("verified path");
                    if name.split('/').any(|p| matches!(p, "" | "." | ".."))
                        || name
                            .chars()
                            .any(|c| c.is_control() || matches!(c, ',' | '=' | '{' | '}'))
                    {
                        return Err(invalid(
                            "Focused workers need explicit relative file names, without directory grants or permission patterns.",
                        ));
                    }
                }
            }
        }
        for item in &spec.queue {
            if !selected.insert(item.package.as_str())
                || !packets.iter().any(|p| p["id"] == item.package)
                || !spec.agents.contains_key(&item.agent)
            {
                return Err(invalid(
                    "Queue entries must name unique approved packages and local workers.",
                ));
            }
        }
        if selected.is_empty() || selected.len() != packets.len() {
            return Err(invalid(
                "Order every package exactly once. Use a smaller workplan to narrow the mandate.",
            ));
        }
        for (name, worker) in &spec.agents {
            let no_team = worker.tools.is_empty() && worker.sub_agents.is_empty();
            let valid_worker = match (spec.runner, &worker.harness) {
                (Runner::Docker, Some(harness)) => {
                    worker.model.is_none()
                        && worker.thinking_budget.is_none()
                        && no_team
                        && harness.model.as_deref().is_none_or(codex_model)
                        && !matches!(
                            harness.effort,
                            Some(ThinkingBudget::Minimal | ThinkingBudget::Max)
                        )
                }
                (Runner::Docker, None) => {
                    worker
                        .model
                        .as_deref()
                        .and_then(|model| model.split_once('/'))
                        .is_some_and(|(p, m)| !p.is_empty() && !m.is_empty())
                        && worker.sub_agents.iter().all(|id| {
                            spec.agents.get(id).is_some_and(|child| {
                                child.harness.is_none() && child.sub_agents.is_empty()
                            })
                        })
                        && worker.tools.len() <= 1
                        && worker.tools.iter().all(|t| t == "file")
                }
                (Runner::Codex, None) => {
                    no_team && worker.model.as_deref().is_some_and(codex_model)
                }
                (Runner::Codex, Some(_)) => false,
            };
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                || worker.instruction.trim().is_empty()
                || !valid_worker
            {
                return Err(invalid(format!(
                    "Invalid worker {name}. Use runner=docker with provider/model or harness.type=codex, or runner=codex with a CLI model ID. A harness has its own optional model and effort and uses one worker with no Docker tools or delegates."
                )));
            }
        }
        if spec.uses_codex() && l.tokens_per_attempt > i64::MAX as u64 {
            return Err(invalid(
                "Codex requires a per-attempt limit in the positive signed 64-bit range.",
            ));
        }
        if spec.codex_transport.app_server() && !spec.uses_codex() {
            return Err(invalid("The App Server transport requires a Codex worker."));
        }
        Ok(spec)
    }
}

/// Preserve review obligations without embedding every reachable node or its history.
pub(super) fn brief(
    plan: &Json,
    base: &str,
    package: &str,
    id: &str,
    limit: usize,
) -> io::Result<Json> {
    let packet = plan["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == package)
        .unwrap();
    let value = payload(plan, packet, base, id)?;
    let size = serde_json::to_vec(&value)?.len();
    if size > limit {
        return Err(invalid(format!(
            "{package} needs {size} brief bytes, above {limit}. Split the package or review its limit."
        )));
    }
    Ok(value)
}

pub(super) fn payload(plan: &Json, packet: &Json, base: &str, id: &str) -> io::Result<Json> {
    let package = &packet["id"];
    let mut targets = serde_json::Map::new();
    for target in packet["implementation_targets"].as_array().unwrap() {
        let key = target.as_str().unwrap();
        let node = &packet["model_slice"]["nodes"][key];
        if node.is_null() {
            return Err(invalid(
                "A required target is missing from the frozen packet.",
            ));
        }
        targets.insert(key.to_owned(), node.clone());
    }
    let mut rules = serde_json::Map::new();
    let mut checks = serde_json::Map::new();
    for requirement in packet["required_checks"]
        .as_array()
        .expect("verified checks")
    {
        let key = requirement["rule"].as_str().expect("verified rule");
        let node = &packet["model_slice"]["nodes"][key];
        if node.is_null() {
            return Err(invalid(
                "A required rule is missing from the frozen packet.",
            ));
        }
        rules.insert(key.to_owned(), node.clone());
        for id in requirement["checks"]
            .as_array()
            .expect("verified check IDs")
        {
            let id = id.as_str().expect("verified check ID");
            let check = &packet["check_plans"][id];
            if check.is_null() {
                return Err(invalid(
                    "A required check is missing from the frozen packet.",
                ));
            }
            checks.insert(id.to_owned(), check.clone());
        }
    }
    let links: Vec<_> = packet["knowledge"]["links"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|link| {
            link["target"]
                .as_str()
                .is_some_and(|t| targets.contains_key(t) || rules.contains_key(t))
        })
        .collect();
    let omitted = packet["context"]["nodes"]
        .as_array()
        .unwrap()
        .len()
        .saturating_sub(targets.len() + rules.len());
    let mut value = json!({
        "format":"gdd-focus-brief/0.1","attempt":id,"package":package,
        "objective":plan["request"]["objective"],"implementation":plan["request"]["implementation"],
        "plan_revision":plan["revision"],"spec_revision":plan["spec_revision"],"base_code_revision":base,
        "packet_revision":crate::canonical_digest(packet),
        "omitted_nodes":omitted,
        "targets":targets,"rules":rules,"check_plans":checks,"knowledge_links":links,
        "sources":packet["model_slice"]["sources"],
        "instructions":"Edit only target work in declared write resources. UNKNOWN grants no new work. Prefer a simpler invariant over special cases. Share tests across claims with distinct assertions. Keep all controls. Report other findings separately. Request context by packet revision. Never self-approve."
    });
    for field in [
        "scope",
        "deliverables",
        "integration_plan",
        "read_resources",
        "snapshot_reads",
        "write_resources",
        "locked_contracts",
        "required_checks",
        "verification_levels",
    ] {
        if let Some(v) = packet.get(field) {
            value[field] = v.clone()
        }
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unrelated_bodies_are_excluded_but_required_checks_and_wiki_pointers_survive() {
        let mut plan: Json = serde_json::from_str(include_str!(
            "../../examples/agent-native/workflow.plan.json"
        ))
        .unwrap();
        let packet = &mut plan["packages"][0];
        packet["model_slice"]["nodes"]["action.tax"]["description"] = json!("unrelated-sentinel");
        packet["check_plans"]["check.extra"] = json!({"description":"unrelated-sentinel"});
        packet["check_plans"]["check.demo.all"]["negative_controls"] = json!(["required-sentinel"]);
        packet["verification_levels"] = json!({"action.discount":"defensive"});
        packet["knowledge"] = json!({"links":[{"target":"action.discount","excerpt_ref":"section-4"},{"target":"action.tax","excerpt_ref":"unrelated-sentinel"}]});
        let data = brief(&plan, "base", "package.discount", "focus.1", 12000).unwrap();
        assert!(!data.to_string().contains("unrelated-sentinel"));
        assert!(data.to_string().contains("required-sentinel"));
        assert_eq!(data["knowledge_links"][0]["excerpt_ref"], "section-4");
        assert_eq!(data["verification_levels"]["action.discount"], "defensive");
    }
}
