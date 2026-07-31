//! Report generation (Markdown / HTML / JSON / CSV).

use std::path::PathBuf;

use serde::Serialize;
use uuid::Uuid;

use crate::db::Database;
use crate::error::Result;
use crate::paths::PlatformPaths;

#[derive(Debug, Clone, Serialize)]
pub struct ReportInput {
    pub title: String,
    pub project: Option<String>,
    pub findings: Vec<Finding>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub title: String,
    pub severity: String,
    pub description: String,
    pub remediation: String,
    pub cwe: Option<String>,
    pub mitre: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GeneratedReport {
    pub id: String,
    pub path: PathBuf,
    pub format: String,
    pub risk_score: f64,
}

pub fn risk_score(findings: &[Finding]) -> f64 {
    if findings.is_empty() {
        return 0.0;
    }
    let total: f64 = findings
        .iter()
        .map(|f| match f.severity.to_lowercase().as_str() {
            "critical" => 10.0,
            "high" => 8.0,
            "medium" => 5.0,
            "low" => 2.0,
            _ => 1.0,
        })
        .sum();
    (total / findings.len() as f64).min(10.0)
}

pub async fn generate(
    paths: &PlatformPaths,
    db: &Database,
    input: &ReportInput,
    format: &str,
) -> Result<GeneratedReport> {
    std::fs::create_dir_all(&paths.reports)?;
    let id = Uuid::new_v4().to_string();
    let score = risk_score(&input.findings);
    let body = match format {
        "html" => render_html(input, score),
        "json" => serde_json::to_string_pretty(input)?,
        "csv" => render_csv(input),
        _ => render_markdown(input, score),
    };
    let ext = match format {
        "html" => "html",
        "json" => "json",
        "csv" => "csv",
        _ => "md",
    };
    let path = paths.reports.join(format!("{id}.{ext}"));
    std::fs::write(&path, body)?;
    db.save_report(&id, &input.title, ext, &path.display().to_string(), Some(score))
        .await?;
    Ok(GeneratedReport {
        id,
        path,
        format: ext.into(),
        risk_score: score,
    })
}

fn render_markdown(input: &ReportInput, score: f64) -> String {
    let mut out = format!(
        "# {}\n\n**Risk score:** {:.1}/10\n\n{}\n\n## Findings\n\n",
        input.title, score, input.summary
    );
    for f in &input.findings {
        out.push_str(&format!(
            "### {} ({})\n\n{}\n\n**Remediation:** {}\n\n",
            f.title, f.severity, f.description, f.remediation
        ));
        if let Some(cwe) = &f.cwe {
            out.push_str(&format!("- CWE: {cwe}\n"));
        }
        if let Some(m) = &f.mitre {
            out.push_str(&format!("- MITRE: {m}\n"));
        }
        out.push('\n');
    }
    out
}

fn render_html(input: &ReportInput, score: f64) -> String {
    let md = render_markdown(input, score);
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{}</title></head><body><pre>{}</pre></body></html>",
        html_escape(&input.title),
        html_escape(&md)
    )
}

fn render_csv(input: &ReportInput) -> String {
    let mut out = String::from("title,severity,description,remediation,cwe,mitre\n");
    for f in &input.findings {
        out.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"\n",
            f.title.replace('"', "'"),
            f.severity,
            f.description.replace('"', "'"),
            f.remediation.replace('"', "'"),
            f.cwe.clone().unwrap_or_default(),
            f.mitre.clone().unwrap_or_default()
        ));
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
