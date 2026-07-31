//! Built-in AI core (provider-agnostic). Offline heuristics + optional LLM HTTP.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::Database;
use crate::error::Result;
use crate::plugin::PluginRegistry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub conversation_id: String,
    pub message: String,
    pub recommendations: Vec<String>,
    pub agent: String,
}

#[derive(Debug, Clone, Copy)]
pub enum AgentKind {
    Installation,
    Update,
    Dependency,
    Plugin,
    Recon,
    WebSecurity,
    Cloud,
    Forensics,
    BlueTeam,
    ThreatHunting,
    Malware,
    Reporting,
    Learning,
    Documentation,
    Automation,
    DevOps,
}

impl AgentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Installation => "installation",
            Self::Update => "update",
            Self::Dependency => "dependency",
            Self::Plugin => "plugin",
            Self::Recon => "recon",
            Self::WebSecurity => "web_security",
            Self::Cloud => "cloud",
            Self::Forensics => "forensics",
            Self::BlueTeam => "blue_team",
            Self::ThreatHunting => "threat_hunting",
            Self::Malware => "malware",
            Self::Reporting => "reporting",
            Self::Learning => "learning",
            Self::Documentation => "documentation",
            Self::Automation => "automation",
            Self::DevOps => "devops",
        }
    }

    pub fn from_query(q: &str) -> Self {
        let q = q.to_lowercase();
        if q.contains("install") {
            Self::Installation
        } else if q.contains("update") {
            Self::Update
        } else if q.contains("recon") || q.contains("scan") || q.contains("nmap") {
            Self::Recon
        } else if q.contains("web") || q.contains("xss") || q.contains("sqli") {
            Self::WebSecurity
        } else if q.contains("cloud") || q.contains("aws") || q.contains("k8s") {
            Self::Cloud
        } else if q.contains("forensic") || q.contains("memory") {
            Self::Forensics
        } else if q.contains("report") {
            Self::Reporting
        } else if q.contains("learn") || q.contains("tutorial") {
            Self::Learning
        } else if q.contains("plugin") {
            Self::Plugin
        } else if q.contains("docker") || q.contains("ci") {
            Self::DevOps
        } else {
            Self::Documentation
        }
    }
}

pub struct AiCore {
    pub provider_url: Option<String>,
    pub api_key: Option<String>,
}

impl AiCore {
    pub fn from_env() -> Self {
        Self {
            provider_url: std::env::var("CYBERSEC_AI_URL").ok(),
            api_key: std::env::var("CYBERSEC_AI_KEY").ok(),
        }
    }

    pub async fn chat(
        &self,
        db: &Database,
        registry: &PluginRegistry,
        conversation_id: Option<&str>,
        user_message: &str,
    ) -> Result<AiResponse> {
        let conversation_id = conversation_id
            .map(|s| s.to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        db.save_ai_memory(&conversation_id, "user", user_message)
            .await?;

        let agent = AgentKind::from_query(user_message);
        let recommendations = recommend_tools(registry, user_message);
        let message = if let Some(url) = &self.provider_url {
            match self.call_provider(url, user_message, &recommendations).await {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!("AI provider failed: {e}; using offline engine");
                    offline_reply(agent, user_message, &recommendations)
                }
            }
        } else {
            offline_reply(agent, user_message, &recommendations)
        };

        db.save_ai_memory(&conversation_id, "assistant", &message)
            .await?;

        Ok(AiResponse {
            conversation_id,
            message,
            recommendations,
            agent: agent.as_str().to_string(),
        })
    }

    async fn call_provider(
        &self,
        url: &str,
        user_message: &str,
        recommendations: &[String],
    ) -> Result<String> {
        let client = reqwest::Client::new();
        let mut req = client.post(url).json(&serde_json::json!({
            "message": user_message,
            "recommendations": recommendations,
            "system": "You are CyberSec OS AI. Help with authorized security testing, tooling, and remediation."
        }));
        if let Some(key) = &self.api_key {
            req = req.bearer_auth(key);
        }
        let resp = req.send().await?.error_for_status()?;
        let body: serde_json::Value = resp.json().await?;
        Ok(body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("No response from provider")
            .to_string())
    }

    pub fn explain_cve(cve: &str) -> String {
        format!(
            "CVE lookup: {cve}. Use NVD/MITRE for authoritative details. Map to affected plugins via `cybersec search`, generate remediation with the Reporting agent, and record findings in a project report."
        )
    }

    pub fn map_mitre(technique: &str) -> String {
        format!(
            "MITRE ATT&CK technique {technique}: recommend correlating with installed tools (`cybersec list`), then document detection/response steps in a workflow."
        )
    }
}

fn recommend_tools(registry: &PluginRegistry, query: &str) -> Vec<String> {
    registry
        .search(query)
        .into_iter()
        .take(5)
        .map(|p| format!("{} — {}", p.id, p.description))
        .collect()
}

fn offline_reply(agent: AgentKind, user_message: &str, recommendations: &[String]) -> String {
    let rec = if recommendations.is_empty() {
        "No direct plugin matches. Try `cybersec search <keyword>` or browse categories.".into()
    } else {
        format!("Suggested tools:\n- {}", recommendations.join("\n- "))
    };
    format!(
        "[{} agent]\nYou asked: {user_message}\n\n{rec}\n\nNext steps:\n1. `cybersec doctor` to verify environment\n2. `cybersec install --tool <id>` for needed plugins\n3. `cybersec launch <id>` to run\n\nAuthorized testing only.",
        agent.as_str()
    )
}
