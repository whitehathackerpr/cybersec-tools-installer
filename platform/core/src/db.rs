use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite, Row};
use uuid::Uuid;

use crate::error::Result;
use crate::plugin::PluginManifest;

#[derive(Clone)]
pub struct Database {
    pool: Pool<Sqlite>,
}

#[derive(Debug, Clone)]
pub struct InstallationRecord {
    pub plugin_id: String,
    pub version: String,
    pub method: String,
    pub status: String,
    pub binary_path: Option<String>,
    pub install_path: Option<String>,
    pub artifacts_json: String,
    pub os: String,
    pub arch: String,
    pub pinned: bool,
}

impl Database {
    pub async fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    async fn migrate(&self) -> Result<()> {
        let sql = include_str!("../../database/migrations/001_init.sql");
        // Split on statement boundaries carefully — execute whole script via batch
        for stmt in split_sql(sql) {
            sqlx::query(stmt).execute(&self.pool).await?;
        }
        Ok(())
    }

    pub async fn upsert_plugin(&self, manifest: &PluginManifest, source: &str) -> Result<()> {
        let manifest_json = serde_json::to_string(manifest)?;
        sqlx::query(
            r#"
            INSERT INTO plugins (id, name, version, author, description, category, license, homepage, manifest_json, checksum_sha256, signature, source, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, datetime('now'))
            ON CONFLICT(id) DO UPDATE SET
                name=excluded.name,
                version=excluded.version,
                author=excluded.author,
                description=excluded.description,
                category=excluded.category,
                license=excluded.license,
                homepage=excluded.homepage,
                manifest_json=excluded.manifest_json,
                checksum_sha256=excluded.checksum_sha256,
                signature=excluded.signature,
                source=excluded.source,
                updated_at=datetime('now')
            "#,
        )
        .bind(&manifest.id)
        .bind(&manifest.name)
        .bind(&manifest.version)
        .bind(&manifest.author)
        .bind(&manifest.description)
        .bind(&manifest.category)
        .bind(&manifest.license)
        .bind(&manifest.homepage)
        .bind(&manifest_json)
        .bind(&manifest.checksum_sha256)
        .bind(&manifest.signature)
        .bind(source)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn record_installation(&self, rec: &InstallationRecord) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO installations (plugin_id, version, method, status, binary_path, install_path, artifacts_json, os, arch, pinned, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, datetime('now'))
            ON CONFLICT(plugin_id) DO UPDATE SET
                version=excluded.version,
                method=excluded.method,
                status=excluded.status,
                binary_path=excluded.binary_path,
                install_path=excluded.install_path,
                artifacts_json=excluded.artifacts_json,
                os=excluded.os,
                arch=excluded.arch,
                pinned=excluded.pinned,
                updated_at=datetime('now')
            "#,
        )
        .bind(&rec.plugin_id)
        .bind(&rec.version)
        .bind(&rec.method)
        .bind(&rec.status)
        .bind(&rec.binary_path)
        .bind(&rec.install_path)
        .bind(&rec.artifacts_json)
        .bind(&rec.os)
        .bind(&rec.arch)
        .bind(if rec.pinned { 1 } else { 0 })
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_installation(&self, plugin_id: &str) -> Result<Option<InstallationRecord>> {
        let row = sqlx::query(
            r#"SELECT plugin_id, version, method, status, binary_path, install_path, artifacts_json, os, arch, pinned
               FROM installations WHERE plugin_id = ?1"#,
        )
        .bind(plugin_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| InstallationRecord {
            plugin_id: r.get("plugin_id"),
            version: r.get("version"),
            method: r.get("method"),
            status: r.get("status"),
            binary_path: r.get("binary_path"),
            install_path: r.get("install_path"),
            artifacts_json: r.get("artifacts_json"),
            os: r.get("os"),
            arch: r.get("arch"),
            pinned: r.get::<i64, _>("pinned") != 0,
        }))
    }

    pub async fn list_installations(&self) -> Result<Vec<InstallationRecord>> {
        let rows = sqlx::query(
            r#"SELECT plugin_id, version, method, status, binary_path, install_path, artifacts_json, os, arch, pinned
               FROM installations ORDER BY plugin_id"#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(|r| InstallationRecord {
                plugin_id: r.get("plugin_id"),
                version: r.get("version"),
                method: r.get("method"),
                status: r.get("status"),
                binary_path: r.get("binary_path"),
                install_path: r.get("install_path"),
                artifacts_json: r.get("artifacts_json"),
                os: r.get("os"),
                arch: r.get("arch"),
                pinned: r.get::<i64, _>("pinned") != 0,
            })
            .collect())
    }

    pub async fn remove_installation(&self, plugin_id: &str) -> Result<()> {
        sqlx::query("DELETE FROM installations WHERE plugin_id = ?1")
            .bind(plugin_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn audit(&self, action: &str, plugin_id: Option<&str>, detail: serde_json::Value) -> Result<()> {
        sqlx::query(
            "INSERT INTO audit_log (action, plugin_id, detail_json) VALUES (?1, ?2, ?3)",
        )
        .bind(action)
        .bind(plugin_id)
        .bind(detail.to_string())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            r#"INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))
               ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=datetime('now')"#,
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let row = sqlx::query("SELECT value FROM settings WHERE key = ?1")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.get("value")))
    }

    pub async fn upsert_favorite(&self, plugin_id: &str) -> Result<()> {
        sqlx::query("INSERT OR IGNORE INTO favorites (plugin_id) VALUES (?1)")
            .bind(plugin_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn create_project(&self, name: &str, description: &str) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO projects (id, name, description) VALUES (?1, ?2, ?3)",
        )
        .bind(&id)
        .bind(name)
        .bind(description)
        .execute(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn save_ai_memory(
        &self,
        conversation_id: &str,
        role: &str,
        content: &str,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO ai_memory (conversation_id, role, content) VALUES (?1, ?2, ?3)",
        )
        .bind(conversation_id)
        .bind(role)
        .bind(content)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn ai_history(&self, conversation_id: &str, limit: i64) -> Result<Vec<(String, String)>> {
        let rows = sqlx::query(
            "SELECT role, content FROM ai_memory WHERE conversation_id = ?1 ORDER BY id DESC LIMIT ?2",
        )
        .bind(conversation_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .rev()
            .map(|r| (r.get("role"), r.get("content")))
            .collect())
    }

    pub async fn save_workflow(&self, id: &str, name: &str, definition: &str) -> Result<()> {
        sqlx::query(
            r#"INSERT INTO workflows (id, name, definition_json, updated_at)
               VALUES (?1, ?2, ?3, datetime('now'))
               ON CONFLICT(id) DO UPDATE SET name=excluded.name, definition_json=excluded.definition_json, updated_at=datetime('now')"#,
        )
        .bind(id)
        .bind(name)
        .bind(definition)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_workflows(&self) -> Result<Vec<(String, String)>> {
        let rows = sqlx::query("SELECT id, name FROM workflows ORDER BY name")
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| (r.get::<String, _>("id"), r.get::<String, _>("name")))
            .collect())
    }

    pub async fn get_workflow(&self, id: &str) -> Result<Option<String>> {
        let row = sqlx::query("SELECT definition_json FROM workflows WHERE id = ?1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.get("definition_json")))
    }

    pub async fn delete_workflow(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM workflows WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn save_report(
        &self,
        id: &str,
        title: &str,
        format: &str,
        path: &str,
        risk_score: Option<f64>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO reports (id, title, format, path, risk_score) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(id)
        .bind(title)
        .bind(format)
        .bind(path)
        .bind(risk_score)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn cache_put(
        &self,
        key: &str,
        path: &str,
        checksum: Option<&str>,
        size: i64,
    ) -> Result<()> {
        sqlx::query(
            r#"INSERT INTO cache_entries (key, path, checksum_sha256, size_bytes, last_access)
               VALUES (?1, ?2, ?3, ?4, datetime('now'))
               ON CONFLICT(key) DO UPDATE SET path=excluded.path, checksum_sha256=excluded.checksum_sha256,
                 size_bytes=excluded.size_bytes, last_access=datetime('now')"#,
        )
        .bind(key)
        .bind(path)
        .bind(checksum)
        .bind(size)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn cache_get(&self, key: &str) -> Result<Option<(String, Option<String>)>> {
        let row = sqlx::query("SELECT path, checksum_sha256 FROM cache_entries WHERE key = ?1")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| (r.get("path"), r.get("checksum_sha256"))))
    }
}

fn split_sql(sql: &str) -> Vec<&str> {
    sql.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with("--"))
        .collect()
}
