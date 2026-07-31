use serde::Serialize;
use tauri::State;
use tokio::sync::Mutex;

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
}

#[tauri::command]
async fn list_plugins(state: State<'_, AppState>) -> Result<Vec<PluginDto>, String> {
    let mut guard = state.platform.lock().await;
    if guard.is_none() {
        let p = Platform::bootstrap(&[])
            .await
            .map_err(|e| e.to_string())?;
        *guard = Some(p);
    }
    let platform = guard.as_ref().unwrap();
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
        })
        .collect())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            platform: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![list_plugins])
        .run(tauri::generate_context!())
        .expect("error while running CyberSec OS desktop");
}
