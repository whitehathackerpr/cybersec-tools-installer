//! Workflow engine — live DAG execution with conditions, parallel groups, variables.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;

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
    #[serde(default)]
    pub variables: HashMap<String, String>,
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub plugin: Option<String>,
    /// Raw shell/binary args (after plugin binary), or standalone command when plugin is None.
    #[serde(default)]
    pub command: Option<Vec<String>>,
    /// When true, run via Docker image from plugin manifest instead of host binary.
    #[serde(default)]
    pub docker: bool,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub parallel_group: Option<String>,
    /// Simple conditions: "always" | "on_success" | "on_failure" | "var:NAME=VALUE"
    #[serde(default)]
    pub condition: Option<String>,
    /// Capture stdout into variable name
    #[serde(default)]
    pub capture_as: Option<String>,
    /// Working directory (supports {{vars}})
    #[serde(default)]
    pub cwd: Option<String>,
    /// Continue workflow even if this step fails
    #[serde(default)]
    pub continue_on_error: bool,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub outputs: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunOptions {
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub variables: HashMap<String, String>,
    #[serde(default)]
    pub work_dir: Option<PathBuf>,
    /// Operator acknowledged authorized use (also reads CYBERSEC_I_AM_AUTHORIZED).
    #[serde(default)]
    pub i_am_authorized: bool,
}

impl Default for WorkflowRunOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            variables: HashMap::new(),
            work_dir: None,
            i_am_authorized: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunResult {
    pub workflow_id: String,
    pub success: bool,
    pub dry_run: bool,
    pub steps: Vec<StepResult>,
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_id: String,
    pub name: String,
    pub success: bool,
    pub skipped: bool,
    pub exit_code: Option<i32>,
    pub output: String,
    pub duration_ms: u128,
}

impl Workflow {
    pub fn from_path(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        let wf: Self = serde_json::from_str(&raw)?;
        wf.validate()?;
        Ok(wf)
    }

    pub fn example_recon_pipeline() -> Self {
        Self {
            id: "recon-basic".into(),
            name: "Basic Recon Pipeline".into(),
            description: "cybersec-recon → report (works without external tools)".into(),
            version: "1.1.0".into(),
            variables: HashMap::from([("target".into(), "example.com".into())]),
            steps: vec![
                WorkflowStep {
                    id: "recon".into(),
                    name: "Run built-in recon".into(),
                    plugin: Some("cybersec-recon".into()),
                    command: Some(vec![
                        "{{target}}".into(),
                        "--no-ports".into(),
                        "--json".into(),
                    ]),
                    docker: false,
                    depends_on: vec![],
                    parallel_group: None,
                    condition: Some("always".into()),
                    capture_as: Some("recon_json".into()),
                    cwd: None,
                    continue_on_error: true,
                    timeout_secs: Some(120),
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "hashident".into(),
                    name: "Self-test hashident in parallel group".into(),
                    plugin: Some("cybersec-hashident".into()),
                    command: Some(vec!["5f4dcc3b5aa765d61d8327deb882cf99".into(), "--json".into()]),
                    docker: false,
                    depends_on: vec![],
                    parallel_group: Some("utils".into()),
                    condition: Some("always".into()),
                    capture_as: Some("hash_json".into()),
                    cwd: None,
                    continue_on_error: true,
                    timeout_secs: Some(30),
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "encoder".into(),
                    name: "List codecs".into(),
                    plugin: Some("cybersec-encoder".into()),
                    command: Some(vec!["--list".into()]),
                    docker: false,
                    depends_on: vec![],
                    parallel_group: Some("utils".into()),
                    condition: Some("always".into()),
                    capture_as: Some("codecs".into()),
                    cwd: None,
                    continue_on_error: true,
                    timeout_secs: Some(30),
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "report".into(),
                    name: "Summarize outputs".into(),
                    plugin: None,
                    command: Some(vec![
                        "python".into(),
                        "-c".into(),
                        "print('workflow-complete')".into(),
                    ]),
                    docker: false,
                    depends_on: vec!["recon".into(), "hashident".into(), "encoder".into()],
                    parallel_group: None,
                    condition: Some("on_success".into()),
                    capture_as: Some("summary".into()),
                    cwd: None,
                    continue_on_error: false,
                    timeout_secs: Some(10),
                    outputs: HashMap::new(),
                },
            ],
        }
    }

    pub fn example_docker_nmap() -> Self {
        Self {
            id: "docker-nmap".into(),
            name: "Docker Nmap".into(),
            description: "Pull/run nmap via container when host binary missing".into(),
            version: "1.0.0".into(),
            variables: HashMap::from([("target".into(), "scanme.nmap.org".into())]),
            steps: vec![WorkflowStep {
                id: "nmap".into(),
                name: "Container nmap".into(),
                plugin: Some("nmap".into()),
                command: Some(vec!["-F".into(), "{{target}}".into()]),
                docker: true,
                depends_on: vec![],
                parallel_group: None,
                condition: Some("always".into()),
                capture_as: Some("nmap_out".into()),
                cwd: None,
                continue_on_error: false,
                timeout_secs: Some(180),
                outputs: HashMap::new(),
            }],
        }
    }

    pub fn example_web_enum() -> Self {
        Self {
            id: "web-enum".into(),
            name: "Web enumeration".into(),
            description: "httpx probe then nuclei templates (install --profile web first)".into(),
            version: "1.0.0".into(),
            variables: HashMap::from([("target".into(), "https://example.com".into())]),
            steps: vec![
                WorkflowStep {
                    id: "httpx".into(),
                    name: "HTTP probe".into(),
                    plugin: Some("httpx".into()),
                    command: Some(vec![
                        "-u".into(),
                        "{{target}}".into(),
                        "-silent".into(),
                        "-status-code".into(),
                    ]),
                    docker: false,
                    depends_on: vec![],
                    parallel_group: None,
                    condition: Some("always".into()),
                    capture_as: Some("httpx_out".into()),
                    cwd: None,
                    continue_on_error: true,
                    timeout_secs: Some(120),
                    outputs: HashMap::new(),
                },
                WorkflowStep {
                    id: "nuclei".into(),
                    name: "Nuclei scan".into(),
                    plugin: Some("nuclei".into()),
                    command: Some(vec![
                        "-u".into(),
                        "{{target}}".into(),
                        "-severity".into(),
                        "medium,high,critical".into(),
                        "-silent".into(),
                    ]),
                    docker: false,
                    depends_on: vec!["httpx".into()],
                    parallel_group: None,
                    condition: Some("on_success".into()),
                    capture_as: Some("nuclei_out".into()),
                    cwd: None,
                    continue_on_error: true,
                    timeout_secs: Some(600),
                    outputs: HashMap::new(),
                },
            ],
        }
    }

    pub fn example_ssl_audit() -> Self {
        Self {
            id: "ssl-audit".into(),
            name: "SSL / TLS audit".into(),
            description: "testssl against a host:port".into(),
            version: "1.0.0".into(),
            variables: HashMap::from([("target".into(), "example.com:443".into())]),
            steps: vec![WorkflowStep {
                id: "testssl".into(),
                name: "testssl.sh".into(),
                plugin: Some("testssl".into()),
                command: Some(vec!["--fast".into(), "{{target}}".into()]),
                docker: false,
                depends_on: vec![],
                parallel_group: None,
                condition: Some("always".into()),
                capture_as: Some("ssl_out".into()),
                cwd: None,
                continue_on_error: true,
                timeout_secs: Some(300),
                outputs: HashMap::new(),
            }],
        }
    }

    pub fn example_hash_crack_assist() -> Self {
        Self {
            id: "hash-crack-assist".into(),
            name: "Hash identify assist".into(),
            description: "Identify hash type with first-party helper before cracking".into(),
            version: "1.0.0".into(),
            variables: HashMap::from([(
                "hash".into(),
                "5f4dcc3b5aa765d61d8327deb882cf99".into(),
            )]),
            steps: vec![WorkflowStep {
                id: "identify".into(),
                name: "Identify hash".into(),
                plugin: Some("cybersec-hashident".into()),
                command: Some(vec!["{{hash}}".into(), "--json".into()]),
                docker: false,
                depends_on: vec![],
                parallel_group: None,
                condition: Some("always".into()),
                capture_as: Some("hash_meta".into()),
                cwd: None,
                continue_on_error: false,
                timeout_secs: Some(30),
                outputs: HashMap::new(),
            }],
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() || self.steps.is_empty() {
            return Err(Error::msg("workflow id and steps are required"));
        }
        let ids: HashSet<_> = self.steps.iter().map(|s| s.id.as_str()).collect();
        if ids.len() != self.steps.len() {
            return Err(Error::msg("duplicate step ids"));
        }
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

pub async fn list(db: &Database) -> Result<Vec<(String, String)>> {
    db.list_workflows().await
}

pub async fn load(db: &Database, id: &str) -> Result<Workflow> {
    let json = db
        .get_workflow(id)
        .await?
        .ok_or_else(|| Error::msg(format!("workflow not found: {id}")))?;
    let wf: Workflow = serde_json::from_str(&json)?;
    wf.validate()?;
    Ok(wf)
}

pub fn bundled_names() -> Vec<&'static str> {
    vec![
        "recon-basic",
        "docker-nmap",
        "web-enum",
        "web-audit",
        "web-deep-enum",
        "web-full",
        "offensive-web",
        "offensive-creds",
        "offensive-msf-help",
        "ssl-audit",
        "hash-crack-assist",
    ]
}

pub fn bundled_by_name(name: &str) -> Option<Workflow> {
    match name {
        "recon-basic" | "recon" => Some(Workflow::example_recon_pipeline()),
        "docker-nmap" | "docker" => Some(Workflow::example_docker_nmap()),
        "web-enum" | "web" => Some(Workflow::example_web_enum()),
        "ssl-audit" | "ssl" => Some(Workflow::example_ssl_audit()),
        "hash-crack-assist" | "hash" => Some(Workflow::example_hash_crack_assist()),
        _ => None,
    }
}

fn workflow_search_paths(name: &str) -> Vec<PathBuf> {
    vec![
        PathBuf::from(name),
        PathBuf::from(format!("platform/workflows/{name}.json")),
        PathBuf::from(format!("platform/workflows/{name}")),
        PathBuf::from(format!("workflows/{name}.json")),
    ]
}

/// Resolve a path, bundled name, on-disk template, or saved DB id.
pub async fn resolve_workflow(path_or_name: &Path, db: &Database) -> Result<Workflow> {
    if path_or_name.exists() {
        return Workflow::from_path(path_or_name);
    }
    let name = path_or_name
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_else(|| path_or_name.to_str().unwrap_or(""));
    if let Some(wf) = bundled_by_name(name) {
        return Ok(wf);
    }
    for candidate in workflow_search_paths(name) {
        if candidate.exists() {
            return Workflow::from_path(&candidate);
        }
    }
    if let Ok(wf) = load(db, name).await {
        return Ok(wf);
    }
    Err(Error::msg(format!(
        "workflow not found: {} (try: {})",
        path_or_name.display(),
        bundled_names().join(", ")
    )))
}

pub async fn run(
    platform: &Platform,
    wf: &Workflow,
    opts: WorkflowRunOptions,
) -> Result<WorkflowRunResult> {
    wf.validate()?;
    let work_dir = opts
        .work_dir
        .clone()
        .unwrap_or_else(|| platform.paths.data.join("workflows").join(&wf.id));
    std::fs::create_dir_all(&work_dir)?;

    let mut completed_ok: HashSet<String> = HashSet::new();
    let mut completed_any: HashSet<String> = HashSet::new();
    let mut results: Vec<StepResult> = Vec::new();
    let mut pending: Vec<WorkflowStep> = wf.steps.clone();
    let mut vars = wf.variables.clone();
    for (k, v) in opts.variables {
        vars.insert(k, v);
    }
    vars.insert("work_dir".into(), work_dir.display().to_string());

    while !pending.is_empty() {
        let ready: Vec<_> = pending
            .iter()
            .filter(|s| s.depends_on.iter().all(|d| completed_any.contains(d)))
            .cloned()
            .collect();
        if ready.is_empty() {
            return Err(Error::msg("workflow stalled — unsatisfied dependencies"));
        }

        // Group by parallel_group; None = sequential singleton groups
        let mut groups: HashMap<String, Vec<WorkflowStep>> = HashMap::new();
        for step in ready {
            let key = step
                .parallel_group
                .clone()
                .unwrap_or_else(|| format!("__solo_{}", step.id));
            groups.entry(key).or_default().push(step);
        }

        for (_g, steps) in groups {
            let mut handles = Vec::new();
            for step in &steps {
                if !should_run(step, &completed_ok, &vars) {
                    results.push(StepResult {
                        step_id: step.id.clone(),
                        name: step.name.clone(),
                        success: true,
                        skipped: true,
                        exit_code: None,
                        output: format!("skipped by condition {:?}", step.condition),
                        duration_ms: 0,
                    });
                    completed_any.insert(step.id.clone());
                    completed_ok.insert(step.id.clone());
                    pending.retain(|s| s.id != step.id);
                    continue;
                }

                let step = step.clone();
                let vars_c = vars.clone();
                let work_dir = work_dir.clone();
                let dry = opts.dry_run;
                let platform_paths_bin = platform.paths.bin.clone();
                let paths = platform.paths.clone();
                let host = platform.host.clone();
                let registry_plugin = step
                    .plugin
                    .as_ref()
                    .and_then(|id| platform.registry.get(id).cloned());

                handles.push(tokio::task::spawn_blocking(move || {
                    execute_step_live(
                        &step,
                        &vars_c,
                        &work_dir,
                        dry,
                        &platform_paths_bin,
                        &paths,
                        &host,
                        registry_plugin.as_ref(),
                    )
                }));
            }

            for handle in handles {
                let (step_id, res, captured) =
                    handle.await.map_err(|e| Error::msg(e.to_string()))?;
                if let Some((k, v)) = captured {
                    vars.insert(k, v);
                }
                let soft = wf
                    .steps
                    .iter()
                    .find(|s| s.id == step_id)
                    .map(|s| s.continue_on_error)
                    .unwrap_or(false);
                if res.success || soft {
                    completed_ok.insert(step_id.clone());
                }
                completed_any.insert(step_id.clone());
                pending.retain(|s| s.id != step_id);
                let mut res = res;
                if !res.success && soft {
                    res.output = format!("{} (continue_on_error)", res.output);
                }
                results.push(res);
            }
        }
    }

    let success = results.iter().all(|r| {
        r.success
            || r.skipped
            || wf
                .steps
                .iter()
                .find(|s| s.id == r.step_id)
                .map(|s| s.continue_on_error)
                .unwrap_or(false)
    });
    Ok(WorkflowRunResult {
        workflow_id: wf.id.clone(),
        success,
        dry_run: opts.dry_run,
        steps: results,
        variables: vars,
    })
}

fn should_run(step: &WorkflowStep, completed_ok: &HashSet<String>, vars: &HashMap<String, String>) -> bool {
    let cond = step.condition.as_deref().unwrap_or("always");
    match cond {
        "always" => true,
        "on_success" => step.depends_on.iter().all(|d| completed_ok.contains(d)),
        "on_failure" => step
            .depends_on
            .iter()
            .any(|d| !completed_ok.contains(d)),
        other if other.starts_with("var:") => {
            // var:NAME=VALUE
            let rest = &other[4..];
            if let Some((k, v)) = rest.split_once('=') {
                vars.get(k).map(|x| x == v).unwrap_or(false)
            } else {
                vars.contains_key(rest)
            }
        }
        _ => true,
    }
}

fn execute_step_live(
    step: &WorkflowStep,
    vars: &HashMap<String, String>,
    work_dir: &Path,
    dry_run: bool,
    platform_bin: &Path,
    paths: &crate::paths::PlatformPaths,
    host: &crate::platform::HostPlatform,
    manifest: Option<&crate::plugin::PluginManifest>,
) -> (String, StepResult, Option<(String, String)>) {
    let started = std::time::Instant::now();
    let args: Vec<String> = step
        .command
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|a| interpolate(&a, vars))
        .collect();

    let cwd = step
        .cwd
        .as_ref()
        .map(|c| PathBuf::from(interpolate(c, vars)))
        .unwrap_or_else(|| work_dir.to_path_buf());
    let _ = std::fs::create_dir_all(&cwd);

    if dry_run {
        let plan = format!(
            "DRY-RUN plugin={:?} docker={} args={:?} cwd={}",
            step.plugin, step.docker, args, cwd.display()
        );
        return (
            step.id.clone(),
            StepResult {
                step_id: step.id.clone(),
                name: step.name.clone(),
                success: true,
                skipped: false,
                exit_code: Some(0),
                output: plan.clone(),
                duration_ms: started.elapsed().as_millis(),
            },
            step.capture_as
                .as_ref()
                .map(|k| (k.clone(), plan)),
        );
    }

    let result = if step.docker {
        crate::docker::run_plugin_container(host, paths, manifest, &args, &cwd)
    } else if let Some(plugin_id) = &step.plugin {
        run_plugin_binary(plugin_id, manifest, platform_bin, &args, &cwd, step.timeout_secs)
    } else if let Some(cmd0) = args.first() {
        run_external(cmd0, &args[1..], &cwd, step.timeout_secs)
    } else {
        Err(Error::msg("step has neither plugin nor command"))
    };

    match result {
        Ok((code, output)) => {
            let success = code == 0;
            let captured = step
                .capture_as
                .as_ref()
                .map(|k| (k.clone(), truncate(&output, 32_000)));
            (
                step.id.clone(),
                StepResult {
                    step_id: step.id.clone(),
                    name: step.name.clone(),
                    success,
                    skipped: false,
                    exit_code: Some(code),
                    output: truncate(&output, 16_000),
                    duration_ms: started.elapsed().as_millis(),
                },
                captured,
            )
        }
        Err(e) => (
            step.id.clone(),
            StepResult {
                step_id: step.id.clone(),
                name: step.name.clone(),
                success: false,
                skipped: false,
                exit_code: None,
                output: e.to_string(),
                duration_ms: started.elapsed().as_millis(),
            },
            None,
        ),
    }
}

fn run_plugin_binary(
    plugin_id: &str,
    manifest: Option<&crate::plugin::PluginManifest>,
    platform_bin: &Path,
    args: &[String],
    cwd: &Path,
    timeout_secs: Option<u64>,
) -> Result<(i32, String)> {
    let bin_name = manifest
        .and_then(|m| m.launch_binary())
        .unwrap_or(plugin_id);

    let resolved = which::which(bin_name)
        .ok()
        .or_else(|| {
            let p = platform_bin.join(bin_name);
            if p.exists() {
                Some(p)
            } else {
                None
            }
        })
        .or_else(|| {
            #[cfg(windows)]
            {
                let p = platform_bin.join(format!("{bin_name}.cmd"));
                if p.exists() {
                    return Some(p);
                }
                let p = platform_bin.join(format!("{bin_name}.exe"));
                if p.exists() {
                    return Some(p);
                }
            }
            None
        })
        .ok_or_else(|| Error::msg(format!("plugin binary not found: {plugin_id} ({bin_name})")))?;

    run_external(&resolved.display().to_string(), args, cwd, timeout_secs)
}

fn run_external(
    program: &str,
    args: &[String],
    cwd: &Path,
    timeout_secs: Option<u64>,
) -> Result<(i32, String)> {
    let mut child = std::process::Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::CommandFailed {
            cmd: format!("{program} {}", args.join(" ")),
            detail: e.to_string(),
        })?;

    let timeout = std::time::Duration::from_secs(timeout_secs.unwrap_or(300));
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::msg(format!(
                    "step timed out after {}s",
                    timeout.as_secs()
                )));
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(40)),
            Err(e) => return Err(Error::msg(e.to_string())),
        }
    }

    let output = child.wait_with_output().map_err(|e| Error::msg(e.to_string()))?;
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    let err = String::from_utf8_lossy(&output.stderr);
    if !err.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&err);
    }
    Ok((output.status.code().unwrap_or(1), text))
}

fn interpolate(s: &str, vars: &HashMap<String, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{{{k}}}}}"), v);
    }
    out
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max])
    }
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_validate() {
        Workflow::example_recon_pipeline().validate().unwrap();
        Workflow::example_docker_nmap().validate().unwrap();
        Workflow::example_web_enum().validate().unwrap();
        Workflow::example_ssl_audit().validate().unwrap();
        Workflow::example_hash_crack_assist().validate().unwrap();
    }

    #[test]
    fn cycle_detected() {
        let mut wf = Workflow::example_recon_pipeline();
        wf.steps[0].depends_on = vec!["report".into()];
        assert!(wf.validate().is_err());
    }

    #[test]
    fn interpolate_vars() {
        let mut m = HashMap::new();
        m.insert("target".into(), "example.com".into());
        assert_eq!(interpolate("-d {{target}}", &m), "-d example.com");
    }
}
