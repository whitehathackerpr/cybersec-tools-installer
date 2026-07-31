use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use tauri::State;
use tokio::sync::Mutex;

use cybersec_core::backup::list_backups;
use cybersec_core::doctor::run_doctor;
use cybersec_core::workflow::{self, WorkflowRunOptions};
use cybersec_core::Platform;

struct AppState {
    platform: Mutex<Option<Platform>>,
}

#[derive(Serialize)]
struct PluginDto {
    id: String,
    name: String,
    category: String,
    description: String,
    version: String,
    installed: bool,
    tags: Vec<String>,
}

#[derive(Serialize)]
struct InstallDto {
    plugin_id: String,
    status: String,
    method: String,
    message: String,
}

#[derive(Serialize)]
struct WorkflowDto {
    id: String,
    name: String,
    description: String,
    bundled: bool,
}

#[derive(Serialize)]
struct DoctorDto {
    ok: bool,
    summary: String,
    json: String,
}

#[derive(Serialize)]
struct SettingsDto {
    data_dir: String,
    config_dir: String,
    require_signature: bool,
    has_docker: bool,
    has_podman: bool,
}

async fn platform(state: &State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.platform.lock().await;
    if guard.is_none() {
        let p = Platform::bootstrap(&[])
            .await
            .map_err(|e| e.to_string())?;
        *guard = Some(p);
    }
    Ok(())
}

#[tauri::command]
async fn list_plugins(state: State<'_, AppState>) -> Result<Vec<PluginDto>, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let installed: std::collections::HashSet<String> = platform
        .db
        .list_installations()
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|i| i.status == "installed")
        .map(|i| i.plugin_id)
        .collect();
    Ok(platform
        .registry
        .list()
        .into_iter()
        .map(|p| PluginDto {
            id: p.id.clone(),
            name: p.name.clone(),
            category: p.category.clone(),
            description: p.description.clone(),
            version: p.version.clone(),
            installed: installed.contains(&p.id),
            tags: p.tags.clone(),
        })
        .collect())
}

#[tauri::command]
async fn search_plugins(state: State<'_, AppState>, query: String) -> Result<Vec<PluginDto>, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let installed: std::collections::HashSet<String> = platform
        .db
        .list_installations()
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|i| i.status == "installed")
        .map(|i| i.plugin_id)
        .collect();
    Ok(platform
        .registry
        .search(&query)
        .into_iter()
        .map(|p| PluginDto {
            id: p.id.clone(),
            name: p.name.clone(),
            category: p.category.clone(),
            description: p.description.clone(),
            version: p.version.clone(),
            installed: installed.contains(&p.id),
            tags: p.tags.clone(),
        })
        .collect())
}

#[tauri::command]
async fn install_plugin(state: State<'_, AppState>, id: String) -> Result<InstallDto, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let r = platform.install(&id, false).await.map_err(|e| e.to_string())?;
    Ok(InstallDto {
        plugin_id: r.plugin_id,
        status: r.status,
        method: r.method,
        message: r.message,
    })
}

#[tauri::command]
async fn remove_plugin(state: State<'_, AppState>, id: String) -> Result<InstallDto, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let r = platform.remove(&id).await.map_err(|e| e.to_string())?;
    Ok(InstallDto {
        plugin_id: r.plugin_id,
        status: r.status,
        method: r.method,
        message: r.message,
    })
}

#[tauri::command]
async fn verify_plugin(state: State<'_, AppState>, id: String) -> Result<(bool, Option<String>), String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    platform.verify(&id).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn doctor(state: State<'_, AppState>) -> Result<DoctorDto, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let report = run_doctor(&platform.paths, &platform.host).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    Ok(DoctorDto {
        ok: report.ok,
        summary: format!(
            "CyberSec OS {} on {}/{} — {}",
            report.platform_version,
            report.os,
            report.arch,
            if report.ok { "OK" } else { "needs attention" }
        ),
        json,
    })
}

#[tauri::command]
async fn list_workflows(state: State<'_, AppState>) -> Result<Vec<WorkflowDto>, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let mut out: Vec<WorkflowDto> = workflow::bundled_names()
        .into_iter()
        .filter_map(|id| {
            workflow::bundled_by_name(id).map(|wf| WorkflowDto {
                id: wf.id,
                name: wf.name,
                description: wf.description,
                bundled: true,
            })
        })
        .collect();
    for (id, name) in workflow::list(&platform.db)
        .await
        .map_err(|e| e.to_string())?
    {
        out.push(WorkflowDto {
            id,
            name,
            description: "saved".into(),
            bundled: false,
        });
    }
    Ok(out)
}

#[tauri::command]
async fn run_workflow(
    state: State<'_, AppState>,
    name: String,
    dry_run: bool,
    vars: HashMap<String, String>,
) -> Result<String, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let path = PathBuf::from(&name);
    let wf = workflow::resolve_workflow(&path, &platform.db)
        .await
        .map_err(|e| e.to_string())?;
    let opts = WorkflowRunOptions {
        dry_run,
        variables: vars,
        work_dir: None,
    };
    let result = workflow::run(platform, &wf, opts)
        .await
        .map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_backup_archives(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    let list = list_backups(&platform.paths).map_err(|e| e.to_string())?;
    Ok(list
        .into_iter()
        .map(|b| format!("{} ({} bytes)", b.path.display(), b.size_bytes))
        .collect())
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<SettingsDto, String> {
    platform(&state).await?;
    let guard = state.platform.lock().await;
    let platform = guard.as_ref().unwrap();
    Ok(SettingsDto {
        data_dir: platform.paths.data.display().to_string(),
        config_dir: platform.paths.config.display().to_string(),
        require_signature: platform.signer.require_signature,
        has_docker: platform.host.has_docker,
        has_podman: platform.host.has_podman,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            platform: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            list_plugins,
            search_plugins,
            install_plugin,
            remove_plugin,
            verify_plugin,
            doctor,
            list_workflows,
            run_workflow,
            list_backup_archives,
            get_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running CyberSec OS desktop");
}
