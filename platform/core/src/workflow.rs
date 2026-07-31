//! Workflow engine — DAG execution with parallel steps, conditions, variables.

use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::Database;
use crate::error::{Error, Result};
use crate::services::Platform;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub variables: HashMap<String, String>,
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    pub plugin: Option<String>,
    pub command: Option<Vec<String>>,
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub parallel_group: Option<String>,
    #[serde(default)]
    pub condition: Option<String>,
    #[serde(default)]
    pub outputs: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunResult {
    pub workflow_id: String,
    pub success: bool,
    pub steps: Vec<StepResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_id: String,
    pub success: bool,
    pub output: String,
}

impl Workflow {
    pub fn example_recon_pipeline() -> Self {
        Self {
            id: "recon-basic".into(),
            name: "Basic Recon Pipeline".into(),
            description: "subfinder → httpx → nuclei → report".into(),
            version: "1.0.0".into(),
            variables: HashMap::from([("target".into(), "example.com".into())]),
            steps: vec![
                WorkflowStep {
                    id: "subfinder".into(),
                    name: "Enumerate subdomains".into(),
                    plugin: Some("subfinder".into()),
                    command: Some(vec!["-d".into(), "{{target}}".into()]),
                    depends_on: vec![],
                    parallel_group: None,
                    condition: None,
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "httpx".into(),
                    name: "Probe HTTP".into(),
                    plugin: Some("httpx".into()),
                    command: Some(vec!["-l".into(), "subdomains.txt".into()]),
                    depends_on: vec!["subfinder".into()],
                    parallel_group: None,
                    condition: None,
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "nuclei".into(),
                    name: "Scan templates".into(),
                    plugin: Some("nuclei".into()),
                    command: Some(vec!["-l".into(), "alive.txt".into()]),
                    depends_on: vec!["httpx".into()],
                    parallel_group: None,
                    condition: None,
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "report".into(),
                    name: "Generate report".into(),
                    plugin: None,
                    command: Some(vec!["report".into()]),
                    depends_on: vec!["nuclei".into()],
                    parallel_group: None,
                    condition: None,
                    outputs: HashMap::new(),
                },
            ],
        }
    }

    pub fn validate(&self) -> Result<()> {
        let ids: HashSet<_> = self.steps.iter().map(|s| s.id.as_str()).collect();
        for step in &self.steps {
            for dep in &step.depends_on {
                if !ids.contains(dep.as_str()) {
                    return Err(Error::msg(format!(
                        "step {} depends on unknown step {dep}",
                        step.id
                    )));
                }
            }
        }
        // Cycle check via Kahn
        let mut indeg: HashMap<&str, usize> = HashMap::new();
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for s in &self.steps {
            indeg.entry(s.id.as_str()).or_insert(0);
            for d in &s.depends_on {
                *indeg.entry(s.id.as_str()).or_insert(0) += 1;
                adj.entry(d.as_str()).or_default().push(s.id.as_str());
            }
        }
        let mut q: VecDeque<&str> = indeg
            .iter()
            .filter(|(_, &v)| v == 0)
            .map(|(k, _)| *k)
            .collect();
        let mut seen = 0;
        while let Some(n) = q.pop_front() {
            seen += 1;
            if let Some(next) = adj.get(n) {
                for m in next {
                    if let Some(e) = indeg.get_mut(m) {
                        *e -= 1;
                        if *e == 0 {
                            q.push_back(m);
                        }
                    }
                }
            }
        }
        if seen != self.steps.len() {
            return Err(Error::msg("workflow contains a cycle"));
        }
        Ok(())
    }
}

pub async fn save(db: &Database, wf: &Workflow) -> Result<()> {
    wf.validate()?;
    let json = serde_json::to_string_pretty(wf)?;
    db.save_workflow(&wf.id, &wf.name, &json).await
}

pub async fn run(platform: &Platform, wf: &Workflow) -> Result<WorkflowRunResult> {
    wf.validate()?;
    let mut completed: HashSet<String> = HashSet::new();
    let mut results = Vec::new();
    let mut pending: Vec<WorkflowStep> = wf.steps.clone();
    let mut vars = wf.variables.clone();

    while !pending.is_empty() {
        let ready: Vec<_> = pending
            .iter()
            .filter(|s| s.depends_on.iter().all(|d| completed.contains(d)))
            .cloned()
            .collect();
        if ready.is_empty() {
            return Err(Error::msg("workflow stalled — unsatisfied dependencies"));
        }

        // Execute ready steps (parallel groups run concurrently)
        let mut handles = Vec::new();
        for step in &ready {
            let step = step.clone();
            let vars = vars.clone();
            handles.push(tokio::spawn(async move { execute_step_dry(&step, &vars) }));
        }

        for (step, handle) in ready.into_iter().zip(handles) {
            let res = handle.await.map_err(|e| Error::msg(e.to_string()))?;
            completed.insert(step.id.clone());
            pending.retain(|s| s.id != step.id);
            if let Some((k, v)) = res.1 {
                vars.insert(k, v);
            }
            results.push(res.0);
        }
    }

    let success = results.iter().all(|r| r.success);
    let _ = platform; // reserved for live plugin launches
    Ok(WorkflowRunResult {
        workflow_id: wf.id.clone(),
        success,
        steps: results,
    })
}

fn execute_step_dry(
    step: &WorkflowStep,
    vars: &HashMap<String, String>,
) -> (StepResult, Option<(String, String)>) {
    let interpolated = step
        .command
        .as_ref()
        .map(|c| {
            c.iter()
                .map(|a| interpolate(a, vars))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();

    let output = format!(
        "step={} plugin={:?} cmd={interpolated}",
        step.id, step.plugin
    );
    (
        StepResult {
            step_id: step.id.clone(),
            success: true,
            output,
        },
        Some((format!("out_{}", step.id), "ok".into())),
    )
}

fn interpolate(s: &str, vars: &HashMap<String, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_validates() {
        Workflow::example_recon_pipeline().validate().unwrap();
    }
}
