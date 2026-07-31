mod style;

use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;
use clap::{Parser, Subcommand};
use cybersec_core::ai::AiCore;
use cybersec_core::backup::{create_backup, list_backups, restore_backup, BackupOptions};
use cybersec_core::doctor::run_doctor;
use cybersec_core::docker::{self, DockerRunProfile};
use cybersec_core::reporting::{generate, Finding, ReportInput};
use cybersec_core::workflow::{
    load as load_workflow, save as save_workflow, Workflow, WorkflowRunOptions,
};
use cybersec_core::Platform;

#[derive(Parser, Debug)]
#[command(
    name = "cybersec",
    version,
    about = "CyberSec OS — cross-platform cybersecurity platform CLI",
    after_help = "  Tip: run `cybersec doctor` or `cybersec list` for a branded console view.\n  Colors respect NO_COLOR / CYBERSEC_NO_COLOR."
)]
struct Cli {
    /// Extra plugin directories
    #[arg(long, global = true)]
    plugin_dir: Vec<PathBuf>,

    /// JSON output where applicable
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Install plugins/tools
    Install {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        tool: Option<String>,
        /// Daily-driver profile: daily|recon|web|password|forensics|offensive
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        force: bool,
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// List curated install profiles
    Profiles,
    /// Update installed plugins
    Update {
        #[arg(long)]
        tool: Option<String>,
        #[arg(long)]
        all: bool,
    },
    /// Remove installed plugins
    Remove {
        #[arg(long)]
        tool: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long, short = 'y')]
        yes: bool,
    },
    /// Verify installation status
    Verify {
        #[arg(long)]
        tool: Option<String>,
    },
    /// List plugins
    List {
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        installed: bool,
    },
    /// Search plugins
    Search { query: String },
    /// Launch a tool
    Launch {
        tool: String,
        /// Acknowledge authorized / legal use (required for offensive-tagged tools)
        #[arg(long)]
        i_am_authorized: bool,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Plugin management
    Plugin {
        #[command(subcommand)]
        action: PluginCmd,
    },
    /// Environment diagnostics
    Doctor,
    /// Download cache management
    Cache {
        #[command(subcommand)]
        action: CacheCmd,
    },
    /// AI assistant
    Ai {
        #[command(subcommand)]
        action: AiCmd,
    },
    /// Workflow engine
    Workflow {
        #[command(subcommand)]
        action: WorkflowCmd,
    },
    /// Report generation
    Report {
        #[command(subcommand)]
        action: ReportCmd,
    },
    /// Marketplace (local catalog / stubs)
    Marketplace {
        #[command(subcommand)]
        action: MarketCmd,
    },
    /// Encrypted backup of managed state
    Backup {
        #[command(subcommand)]
        action: BackupCmd,
    },
    /// Docker / Podman helpers
    Docker {
        #[command(subcommand)]
        action: DockerCmd,
    },
    /// Run legacy Bash installer suite
    Legacy {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Show version details
    Version,
}

#[derive(Subcommand, Debug)]
enum PluginCmd {
    List,
    Info { id: String },
    /// Sign a plugin.json (in catalog/first-party or --path)
    Sign {
        id: Option<String>,
        #[arg(long)]
        path: Option<PathBuf>,
        /// Sign with the official first-party / CI secret (cybersec-dev)
        #[arg(long)]
        official: bool,
    },
    /// Verify plugin signature
    Verify {
        id: Option<String>,
        #[arg(long)]
        path: Option<PathBuf>,
    },
    Validate { id: String },
    /// Show / rotate local signing keystore
    Keygen {
        #[arg(long)]
        rotate: bool,
    },
}

#[derive(Subcommand, Debug)]
enum CacheCmd {
    Info,
    Clear,
}

#[derive(Subcommand, Debug)]
enum AiCmd {
    Chat {
        message: String,
        #[arg(long)]
        conversation: Option<String>,
    },
    Cve { id: String },
    Mitre { technique: String },
}

#[derive(Subcommand, Debug)]
enum WorkflowCmd {
    /// List built-in + saved workflows
    List,
    /// Print example workflow JSON
    Example {
        #[arg(long, default_value = "recon")]
        kind: String,
    },
    /// Validate a workflow file
    Validate { path: PathBuf },
    /// Save workflow JSON into the local DB
    Save { path: PathBuf },
    /// Run a workflow file, bundled name, or saved id
    Run {
        /// Path, bundled name (e.g. recon-basic), or omit with --id
        path: Option<PathBuf>,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        dry_run: bool,
        /// Acknowledge authorized use (required for offensive-* workflows when not dry-run)
        #[arg(long)]
        i_am_authorized: bool,
        /// Override variables as key=value (repeatable)
        #[arg(long = "var", value_name = "KEY=VALUE")]
        vars: Vec<String>,
        #[arg(long)]
        work_dir: Option<PathBuf>,
        /// After success, generate a markdown report from captured outputs
        #[arg(long)]
        report: bool,
        #[arg(long, default_value = "Workflow report")]
        report_title: String,
    },
    /// Delete a saved workflow
    Delete { id: String },
}

#[derive(Subcommand, Debug)]
enum ReportCmd {
    Generate {
        #[arg(long, default_value = "markdown")]
        format: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        summary: String,
    },
}

#[derive(Subcommand, Debug)]
enum MarketCmd {
    Search { query: String },
    Info { id: String },
}

#[derive(Subcommand, Debug)]
enum BackupCmd {
    /// Create AES-256-GCM encrypted backup (.csosbak)
    Create {
        #[arg(long, env = "CYBERSEC_BACKUP_PASSWORD")]
        password: String,
        #[arg(long)]
        include_cache: bool,
    },
    /// Restore from .csosbak
    Restore {
        archive: PathBuf,
        #[arg(long, env = "CYBERSEC_BACKUP_PASSWORD")]
        password: String,
        #[arg(long)]
        force: bool,
    },
    List,
}

#[derive(Subcommand, Debug)]
enum DockerCmd {
    /// Pull + install docker-backed plugin shim
    Install { tool: String },
    /// Run a plugin via Docker/Podman
    Run {
        tool: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// docker/podman compose up for platform/docker/docker-compose.tools.yml
    Compose {
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long, default_value = "tools")]
        profile: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    match &cli.command {
        Commands::Legacy { args } => return run_legacy(args),
        Commands::Version => {
            if !cli.json {
                style::print_banner();
            }
            println!(
                "{} {}",
                style::accent("CyberSec OS"),
                cybersec_core::VERSION
            );
            return Ok(());
        }
        _ => {}
    }

    let platform = Platform::bootstrap(&cli.plugin_dir)
        .await
        .context("failed to bootstrap platform")?;

    match cli.command {
        Commands::Install {
            all,
            category,
            tool,
            profile,
            force,
            yes: _,
        } => {
            let results = if all {
                platform.install_all(force).await?
            } else if let Some(prof) = profile {
                if prof == "offensive" {
                    cybersec_core::ethics::print_warning();
                    eprintln!(
                        "Installing offensive profile — authorized penetration testing only."
                    );
                }
                platform.install_profile(&prof, force).await?
            } else if let Some(cat) = category {
                platform.install_category(&cat, force).await?
            } else if let Some(id) = tool {
                vec![platform.install(&id, force).await?]
            } else {
                anyhow::bail!(
                    "specify --all, --profile <name>, --category <name>, or --tool <id>"
                );
            };
            let failed = results.iter().filter(|r| r.status == "failed").count();
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                for r in &results {
                    println!(
                        "[{}] {} ({}) — {}",
                        r.status, r.plugin_id, r.method, r.message
                    );
                }
            }
            if failed > 0 {
                std::process::exit(1);
            }
        }
        Commands::Profiles => {
            for p in cybersec_core::profiles::list() {
                println!(
                    "{:12} — {} ({} tools)\n             {}",
                    p.id,
                    p.name,
                    p.tools.len(),
                    p.description
                );
            }
        }
        Commands::Update { tool, all } => {
            if all {
                for p in platform.registry.list() {
                    match platform.update(&p.id).await {
                        Ok(r) => println!("updated {} — {}", r.plugin_id, r.status),
                        Err(e) => eprintln!("update {}: {e}", p.id),
                    }
                }
            } else if let Some(id) = tool {
                let r = platform.update(&id).await?;
                println!("{} — {}", r.plugin_id, r.status);
            } else {
                anyhow::bail!("specify --tool <id> or --all");
            }
        }
        Commands::Remove {
            tool,
            category,
            all,
            yes,
        } => {
            if !yes && !all {
                // non-interactive default requires --yes for bulk; single tool ok
            }
            let ids: Vec<String> = if all {
                if !yes {
                    anyhow::bail!("refusing to remove all without --yes");
                }
                platform
                    .db
                    .list_installations()
                    .await?
                    .into_iter()
                    .map(|i| i.plugin_id)
                    .collect()
            } else if let Some(cat) = category {
                platform
                    .registry
                    .by_category(&cat)
                    .into_iter()
                    .map(|p| p.id.clone())
                    .collect()
            } else if let Some(id) = tool {
                vec![id]
            } else {
                anyhow::bail!("specify --tool, --category, or --all --yes");
            };
            for id in ids {
                match platform.remove(&id).await {
                    Ok(r) => println!("removed {}", r.plugin_id),
                    Err(e) => eprintln!("remove {id}: {e}"),
                }
            }
        }
        Commands::Verify { tool } => {
            let plugins: Vec<_> = if let Some(id) = tool {
                vec![platform.registry.require(&id)?.clone()]
            } else {
                platform.registry.list().into_iter().cloned().collect()
            };
            let mut missing = 0;
            for p in plugins {
                let (ok, path) = platform.verify(&p.id).await?;
                let mark = if ok {
                    style::label_ok("OK")
                } else {
                    style::label_fail("MISSING")
                };
                if !ok {
                    missing += 1;
                }
                println!(
                    "{mark:7} {} {}",
                    style::accent(&format!("{:20}", p.id)),
                    style::dim(&path.unwrap_or_else(|| "-".into()))
                );
            }
            if missing > 0 {
                std::process::exit(1);
            }
        }
        Commands::List {
            category,
            installed,
        } => {
            if !cli.json {
                style::print_banner();
                style::print_separator();
            }
            let plugins = if let Some(cat) = category {
                platform.registry.by_category(&cat)
            } else {
                platform.registry.list()
            };
            let installed_set: std::collections::HashSet<String> = if installed {
                platform
                    .db
                    .list_installations()
                    .await?
                    .into_iter()
                    .map(|i| i.plugin_id)
                    .collect()
            } else {
                Default::default()
            };
            for p in plugins {
                if installed && !installed_set.contains(&p.id) {
                    continue;
                }
                if cli.json {
                    println!(
                        "{:20} [{:10}] {}",
                        p.id, p.category, p.description
                    );
                } else {
                    println!(
                        "{} {} {}",
                        style::accent(&format!("{:20}", p.id)),
                        style::dim(&format!("[{:10}]", p.category)),
                        p.description
                    );
                }
            }
        }
        Commands::Search { query } => {
            for p in platform.registry.search(&query) {
                if cli.json {
                    println!("{:20} [{:10}] {}", p.id, p.category, p.description);
                } else {
                    println!(
                        "{} {} {}",
                        style::accent(&format!("{:20}", p.id)),
                        style::dim(&format!("[{:10}]", p.category)),
                        p.description
                    );
                }
            }
        }
        Commands::Launch {
            tool,
            i_am_authorized,
            args,
        } => {
            let status = platform.launch_with_auth(&tool, &args, i_am_authorized)?;
            std::process::exit(status.code().unwrap_or(1));
        }
        Commands::Plugin { action } => match action {
            PluginCmd::List => {
                for p in platform.registry.list() {
                    let sig = if p.signature.is_some() { "signed" } else { "unsigned" };
                    println!("{} {} [{sig}] — {}", p.id, p.version, p.name);
                }
            }
            PluginCmd::Info { id } => {
                let p = platform.registry.require(&id)?;
                println!("{}", serde_json::to_string_pretty(p)?);
            }
            PluginCmd::Sign { id, path, official } => {
                let plugin_path = if let Some(p) = path {
                    p
                } else {
                    let id = id.ok_or_else(|| anyhow::anyhow!("provide id or --path"))?;
                    platform
                        .registry
                        .source_path(&id)
                        .ok_or_else(|| anyhow::anyhow!("no on-disk plugin.json for {id}"))?
                        .to_path_buf()
                };
                let signer = if official {
                    cybersec_core::signing::PluginSigner::default_dev()
                } else {
                    platform.signer.clone()
                };
                let signed = signer.sign_plugin_file(&plugin_path)?;
                println!(
                    "signed {} ({}) -> {}",
                    signed.id,
                    signer.key_id,
                    signed.signature.unwrap_or_default()
                );
                println!("wrote {}", plugin_path.display());
            }
            PluginCmd::Verify { id, path } => {
                let manifest = if let Some(p) = path {
                    cybersec_core::plugin::PluginManifest::from_path(&p)?
                } else {
                    let id = id.ok_or_else(|| anyhow::anyhow!("provide id or --path"))?;
                    platform.registry.require(&id)?.clone()
                };
                match &manifest.signature {
                    Some(sig) => {
                        if platform.signer.verify(&manifest, sig)? {
                            println!("OK: {} signature valid ({})", manifest.id, platform.signer.key_id);
                        } else {
                            anyhow::bail!("INVALID signature for {}", manifest.id);
                        }
                    }
                    None => anyhow::bail!("{} is unsigned", manifest.id),
                }
            }
            PluginCmd::Validate { id } => {
                let p = platform.registry.require(&id)?;
                p.validate_basic()?;
                platform.signer.verify_manifest_policy(p)?;
                println!("ok: {id}");
            }
            PluginCmd::Keygen { rotate } => {
                if rotate {
                    let signer = cybersec_core::signing::PluginSigner::generate("cybersec-local");
                    let path = signer.persist(&platform.paths)?;
                    println!("rotated keystore key_id={} path={}", signer.key_id, path.display());
                } else {
                    println!(
                        "key_id={} path={}",
                        platform.signer.key_id,
                        cybersec_core::signing::PluginSigner::key_path(&platform.paths).display()
                    );
                }
            }
        },
        Commands::Doctor => {
            let report = run_doctor(&platform.paths, &platform.host)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                style::print_banner();
                style::print_separator();
                println!(
                    "{} {} on {}/{}",
                    style::accent("CyberSec OS"),
                    report.platform_version,
                    report.os,
                    report.arch
                );
                println!("{} {}", style::dim("data:"), report.paths.data);
                println!("{} {}", style::dim("bin: "), report.paths.bin);
                println!("{} {}", style::dim("db:  "), report.paths.db);
                for c in &report.runtimes {
                    let mark = if c.available {
                        style::label_ok("OK")
                    } else {
                        style::label_fail("MISSING")
                    };
                    println!("runtime {:10} {mark}", c.name);
                }
                for c in &report.package_managers {
                    let mark = if c.available {
                        style::label_ok("OK")
                    } else {
                        style::dim("-")
                    };
                    println!("pkg     {:10} {mark}", c.name);
                }
                println!("{}", style::dim("trust:"));
                for c in &report.trust {
                    let mark = if c.available {
                        style::label_ok("ON")
                    } else {
                        style::dim("off")
                    };
                    println!("  {:22} {mark} — {}", c.name, c.detail);
                }
                style::print_separator();
                if report.ok {
                    println!("doctor {}", style::label_ok("OK"));
                } else {
                    println!("doctor {}", style::label_warn("NEEDS ATTENTION"));
                }
            }
        }
        Commands::Cache { action } => {
            let cache = platform.cache();
            match action {
                CacheCmd::Info => {
                    println!(
                        "cache={} size_bytes={}",
                        platform.paths.cache.display(),
                        cache.size_bytes()?
                    );
                }
                CacheCmd::Clear => {
                    cache.clear()?;
                    println!("cache cleared");
                }
            }
        }
        Commands::Ai { action } => {
            let ai = AiCore::from_env();
            match action {
                AiCmd::Chat {
                    message,
                    conversation,
                } => {
                    let resp = ai
                        .chat(
                            &platform.db,
                            &platform.registry,
                            conversation.as_deref(),
                            &message,
                        )
                        .await?;
                    if cli.json {
                        println!("{}", serde_json::to_string_pretty(&resp)?);
                    } else {
                        println!("conversation: {}", resp.conversation_id);
                        println!("agent: {}", resp.agent);
                        println!("{}", resp.message);
                    }
                }
                AiCmd::Cve { id } => println!("{}", AiCore::explain_cve(&id)),
                AiCmd::Mitre { technique } => println!("{}", AiCore::map_mitre(&technique)),
            }
        }
        Commands::Workflow { action } => match action {
            WorkflowCmd::List => {
                println!("bundled:");
                for name in cybersec_core::workflow::bundled_names() {
                    println!("  {name}");
                }
                println!("saved:");
                for (id, name) in cybersec_core::workflow::list(&platform.db).await? {
                    println!("  {id} — {name}");
                }
            }
            WorkflowCmd::Example { kind } => {
                let wf = match kind.as_str() {
                    "docker" | "docker-nmap" => Workflow::example_docker_nmap(),
                    "web" | "web-enum" => Workflow::example_web_enum(),
                    "ssl" | "ssl-audit" => Workflow::example_ssl_audit(),
                    "hash" | "hash-crack-assist" => Workflow::example_hash_crack_assist(),
                    _ => Workflow::example_recon_pipeline(),
                };
                println!("{}", serde_json::to_string_pretty(&wf)?);
            }
            WorkflowCmd::Validate { path } => {
                let wf = Workflow::from_path(&path)?;
                println!("ok: {} ({} steps)", wf.id, wf.steps.len());
            }
            WorkflowCmd::Save { path } => {
                let wf = Workflow::from_path(&path)?;
                save_workflow(&platform.db, &wf).await?;
                println!("saved workflow {}", wf.id);
            }
            WorkflowCmd::Run {
                path,
                id,
                dry_run,
                i_am_authorized,
                vars,
                work_dir,
                report,
                report_title,
            } => {
                let wf = if let Some(id) = id {
                    load_workflow(&platform.db, &id).await?
                } else if let Some(path) = path {
                    cybersec_core::workflow::resolve_workflow(&path, &platform.db).await?
                } else {
                    anyhow::bail!("provide workflow path/name or --id");
                };
                if cybersec_core::ethics::workflow_requires_authorization(&wf.id)
                    && !dry_run
                    && !cybersec_core::ethics::is_authorized(i_am_authorized)
                {
                    cybersec_core::ethics::print_warning();
                    anyhow::bail!("{}", cybersec_core::ethics::deny_message(&format!("workflow {}", wf.id)));
                }
                if cybersec_core::ethics::workflow_requires_authorization(&wf.id) && !dry_run {
                    cybersec_core::ethics::print_warning();
                }
                let mut overrides = std::collections::HashMap::new();
                for v in vars {
                    let (k, val) = v
                        .split_once('=')
                        .ok_or_else(|| anyhow::anyhow!("--var expects KEY=VALUE, got {v}"))?;
                    overrides.insert(k.to_string(), val.to_string());
                }
                if dry_run {
                    println!(
                        "dry-run workflow {} — {} steps, vars={:?}",
                        wf.id,
                        wf.steps.len(),
                        overrides.keys().collect::<Vec<_>>()
                    );
                    for step in &wf.steps {
                        println!(
                            "  - {} [{}] plugin={:?} docker={} deps={:?}",
                            step.id, step.name, step.plugin, step.docker, step.depends_on
                        );
                    }
                }
                let opts = WorkflowRunOptions {
                    dry_run,
                    variables: overrides,
                    work_dir,
                    i_am_authorized,
                };
                let result = cybersec_core::workflow::run(&platform, &wf, opts).await?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                } else {
                    for s in &result.steps {
                        let mark = if s.skipped {
                            style::label_warn("SKIP")
                        } else if s.success {
                            style::label_ok("OK")
                        } else {
                            style::label_fail("FAIL")
                        };
                        println!(
                            "[{mark}] {} ({}ms) exit={:?}",
                            s.step_id, s.duration_ms, s.exit_code
                        );
                        if !s.output.is_empty() {
                            println!("  {}", style::dim(s.output.lines().next().unwrap_or("")));
                        }
                    }
                    style::print_separator();
                    if result.success {
                        println!(
                            "workflow {} — {}",
                            result.workflow_id,
                            style::label_ok("success")
                        );
                    } else {
                        println!(
                            "workflow {} — {}",
                            result.workflow_id,
                            style::label_fail("failed")
                        );
                    }
                }
                if report && result.success && !dry_run {
                    let mut summary =
                        format!("Workflow `{}` completed successfully.\n\n", result.workflow_id);
                    for (k, v) in &result.variables {
                        let preview: String = v.chars().take(500).collect();
                        summary.push_str(&format!("### {k}\n```\n{preview}\n```\n"));
                    }
                    let input = ReportInput {
                        title: report_title,
                        project: None,
                        summary,
                        findings: vec![],
                    };
                    let rep =
                        generate(&platform.paths, &platform.db, &input, "markdown").await?;
                    println!(
                        "report {} risk={:.1} path={}",
                        rep.id,
                        rep.risk_score,
                        rep.path.display()
                    );
                }
                if !result.success {
                    std::process::exit(1);
                }
            }
            WorkflowCmd::Delete { id } => {
                platform.db.delete_workflow(&id).await?;
                println!("deleted {id}");
            }
        },
        Commands::Report { action } => match action {
            ReportCmd::Generate {
                format,
                title,
                summary,
            } => {
                let input = ReportInput {
                    title,
                    project: None,
                    summary,
                    findings: vec![Finding {
                        title: "Example finding".into(),
                        severity: "medium".into(),
                        description: "Replace with real scan results.".into(),
                        remediation: "Follow vendor guidance.".into(),
                        cwe: Some("CWE-200".into()),
                        mitre: Some("T1046".into()),
                    }],
                };
                let report = generate(&platform.paths, &platform.db, &input, &format).await?;
                println!(
                    "report {} risk={:.1} path={}",
                    report.id,
                    report.risk_score,
                    report.path.display()
                );
            }
        },
        Commands::Marketplace { action } => match action {
            MarketCmd::Search { query } => {
                for p in platform.registry.search(&query) {
                    println!("{:20} v{} — {}", p.id, p.version, p.description);
                }
            }
            MarketCmd::Info { id } => {
                let p = platform.registry.require(&id)?;
                println!("{}", serde_json::to_string_pretty(p)?);
            }
        },
        Commands::Backup { action } => match action {
            BackupCmd::Create {
                password,
                include_cache,
            } => {
                let opts = BackupOptions {
                    password,
                    include_cache,
                };
                let info = create_backup(&platform.paths, &opts)?;
                println!(
                    "backup {} ({} bytes) includes={:?}",
                    info.path.display(),
                    info.size_bytes,
                    info.includes
                );
            }
            BackupCmd::Restore {
                archive,
                password,
                force,
            } => {
                let names = restore_backup(&platform.paths, &archive, &password, force)?;
                println!("restored {} entries from {}", names.len(), archive.display());
            }
            BackupCmd::List => {
                for b in list_backups(&platform.paths)? {
                    println!("{} ({} bytes)", b.path.display(), b.size_bytes);
                }
            }
        },
        Commands::Docker { action } => match action {
            DockerCmd::Install { tool } => {
                let manifest = platform.registry.require(&tool)?;
                let profile = DockerRunProfile::from_manifest(manifest)?;
                docker::pull(&platform.host, &profile.image)?;
                let shim = docker::write_docker_shim(&platform.paths, &platform.host, manifest)?;
                println!("docker image {} ready", profile.image);
                println!("shim {}", shim.display());
            }
            DockerCmd::Run { tool, args } => {
                let manifest = platform.registry.require(&tool)?;
                let cwd = std::env::current_dir()?;
                let (code, out) = docker::run_plugin_container(
                    &platform.host,
                    &platform.paths,
                    Some(manifest),
                    &args,
                    &cwd,
                )?;
                print!("{out}");
                std::process::exit(code);
            }
            DockerCmd::Compose { file, profile } => {
                let file = file.unwrap_or_else(|| {
                    PathBuf::from("platform/docker/docker-compose.tools.yml")
                });
                docker::compose_up(&platform.host, &file, &[profile.as_str()])?;
                println!("compose up ok ({})", file.display());
            }
        },
        Commands::Legacy { .. } | Commands::Version => unreachable!(),
    }

    Ok(())
}

fn run_legacy(args: &[String]) -> anyhow::Result<()> {
    let script = PathBuf::from("cybersec-legacy");
    let alt = PathBuf::from("cybersec");
    let legacy = if script.exists() {
        script
    } else if alt.exists() {
        eprintln!("warning: using historical Bash `cybersec` as legacy entrypoint");
        alt
    } else {
        anyhow::bail!("cybersec-legacy not found; run from repository root");
    };

    #[cfg(windows)]
    {
        let status = Command::new("bash")
            .arg(&legacy)
            .args(args)
            .status()
            .context("failed to invoke bash for legacy shim (install Git Bash/WSL)")?;
        std::process::exit(status.code().unwrap_or(1));
    }
    #[cfg(not(windows))]
    {
        let status = Command::new(&legacy).args(args).status()?;
        std::process::exit(status.code().unwrap_or(1));
    }
}
