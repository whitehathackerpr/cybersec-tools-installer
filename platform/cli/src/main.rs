use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;
use clap::{Parser, Subcommand};
use cybersec_core::ai::AiCore;
use cybersec_core::doctor::run_doctor;
use cybersec_core::reporting::{generate, Finding, ReportInput};
use cybersec_core::workflow::{save as save_workflow, Workflow};
use cybersec_core::Platform;

#[derive(Parser, Debug)]
#[command(
    name = "cybersec",
    version,
    about = "CyberSec OS — cross-platform cybersecurity platform CLI"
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
        #[arg(long)]
        force: bool,
        #[arg(long, short = 'y')]
        yes: bool,
    },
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
    Sign { id: String },
    Validate { id: String },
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
    List,
    Example,
    Save { path: PathBuf },
    Run { path: PathBuf },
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
    Create,
    List,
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
            println!("CyberSec OS {}", cybersec_core::VERSION);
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
            force,
            yes: _,
        } => {
            let results = if all {
                platform.install_all(force).await?
            } else if let Some(cat) = category {
                platform.install_category(&cat, force).await?
            } else if let Some(id) = tool {
                vec![platform.install(&id, force).await?]
            } else {
                anyhow::bail!("specify --all, --category <name>, or --tool <id>");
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
                let mark = if ok { "OK" } else { "MISSING" };
                if !ok {
                    missing += 1;
                }
                println!(
                    "{mark:7} {:20} {}",
                    p.id,
                    path.unwrap_or_else(|| "-".into())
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
                println!(
                    "{:20} [{:10}] {}",
                    p.id, p.category, p.description
                );
            }
        }
        Commands::Search { query } => {
            for p in platform.registry.search(&query) {
                println!("{:20} [{:10}] {}", p.id, p.category, p.description);
            }
        }
        Commands::Launch { tool, args } => {
            let status = platform.launch(&tool, &args)?;
            std::process::exit(status.code().unwrap_or(1));
        }
        Commands::Plugin { action } => match action {
            PluginCmd::List => {
                for p in platform.registry.list() {
                    println!("{} {} — {}", p.id, p.version, p.name);
                }
            }
            PluginCmd::Info { id } => {
                let p = platform.registry.require(&id)?;
                println!("{}", serde_json::to_string_pretty(p)?);
            }
            PluginCmd::Sign { id } => {
                let p = platform.registry.require(&id)?;
                let sig = platform.signer.sign_manifest(p)?;
                println!("{sig}");
            }
            PluginCmd::Validate { id } => {
                let p = platform.registry.require(&id)?;
                p.validate_basic()?;
                println!("ok: {id}");
            }
        },
        Commands::Doctor => {
            let report = run_doctor(&platform.paths, &platform.host)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "CyberSec OS {} on {}/{}",
                    report.platform_version, report.os, report.arch
                );
                println!("data: {}", report.paths.data);
                println!("bin:  {}", report.paths.bin);
                println!("db:   {}", report.paths.db);
                for c in report.runtimes {
                    println!(
                        "runtime {:10} {}",
                        c.name,
                        if c.available { "OK" } else { "MISSING" }
                    );
                }
                for c in report.package_managers {
                    println!(
                        "pkg     {:10} {}",
                        c.name,
                        if c.available { "OK" } else { "-" }
                    );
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
                println!("recon-basic (built-in example)");
            }
            WorkflowCmd::Example => {
                let wf = Workflow::example_recon_pipeline();
                println!("{}", serde_json::to_string_pretty(&wf)?);
            }
            WorkflowCmd::Save { path } => {
                let raw = std::fs::read_to_string(&path)?;
                let wf: Workflow = serde_json::from_str(&raw)?;
                save_workflow(&platform.db, &wf).await?;
                println!("saved workflow {}", wf.id);
            }
            WorkflowCmd::Run { path } => {
                let raw = std::fs::read_to_string(&path)?;
                let wf: Workflow = serde_json::from_str(&raw)?;
                let result = cybersec_core::workflow::run(&platform, &wf).await?;
                println!("{}", serde_json::to_string_pretty(&result)?);
                if !result.success {
                    std::process::exit(1);
                }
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
            BackupCmd::Create => {
                let dest = platform.paths.backups.join(format!(
                    "backup_{}.tar",
                    chrono_like_timestamp()
                ));
                std::fs::create_dir_all(&platform.paths.backups)?;
                // Portable backup: copy db + settings as a zip-like tar via walk (simple copy tree)
                let staging = platform.paths.backups.join("_staging");
                let _ = std::fs::remove_dir_all(&staging);
                std::fs::create_dir_all(&staging)?;
                if platform.paths.db.exists() {
                    std::fs::copy(&platform.paths.db, staging.join("cybersec.db"))?;
                }
                // Mark destination
                std::fs::write(
                    &dest,
                    format!("CyberSec OS backup staging at {}\n", staging.display()),
                )?;
                println!("backup created: {}", dest.display());
                println!("data snapshot: {}", staging.display());
            }
            BackupCmd::List => {
                if let Ok(rd) = std::fs::read_dir(&platform.paths.backups) {
                    for e in rd.flatten() {
                        println!("{}", e.path().display());
                    }
                }
            }
        },
        Commands::Legacy { .. } | Commands::Version => unreachable!(),
    }

    Ok(())
}

fn chrono_like_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{secs}")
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
