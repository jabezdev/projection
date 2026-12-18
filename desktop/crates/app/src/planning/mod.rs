mod credentials;
mod fetch;
mod plan;
mod pco;
mod references;
#[cfg(test)]
mod tests;

use serde::Serialize;
use tauri::Manager;

use crate::commands::DataDir;
use credentials::Credentials;
use plan::{Plan, PlanSummary};

const PLANS_PER_TYPE: u8 = 6;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanningStatus {
    planning_center: bool,
}

fn dir(app: &tauri::AppHandle) -> std::path::PathBuf {
    app.state::<DataDir>().0.clone()
}

fn connected(app: &tauri::AppHandle) -> Result<Credentials, String> {
    let saved = Credentials::load(&dir(app));
    saved.pair().map(|_| saved.clone()).ok_or_else(|| "Connect Planning Center first: Settings, Planning.".to_string())
}

fn numeric(id: &str) -> Result<&str, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err("That Planning Center id is not valid.".into());
    }
    Ok(id)
}

#[tauri::command]
pub fn planning_status(app: tauri::AppHandle) -> PlanningStatus {
    PlanningStatus { planning_center: Credentials::load(&dir(&app)).pair().is_some() }
}

#[tauri::command]
pub async fn connect_planning_center(app: tauri::AppHandle, app_id: String, secret: String) -> Result<(), String> {
    let (id, secret) = (app_id.trim().to_string(), secret.trim().to_string());
    if id.is_empty() || secret.is_empty() {
        return Err("Enter both the application id and the secret.".into());
    }
    fetch::pco("/service_types?per_page=1", &id, &secret).await.map_err(|e| e.to_string())?;
    Credentials { app_id: Some(id), secret: Some(secret) }.save(&dir(&app)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn disconnect_planning_center(app: tauri::AppHandle) -> Result<(), String> {
    Credentials::forget(&dir(&app)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pco_plans(app: tauri::AppHandle) -> Result<Vec<PlanSummary>, String> {
    let saved = connected(&app)?;
    let (id, secret) = saved.pair().ok_or("Connect Planning Center first.")?;
    let types = pco::service_types(&fetch::pco("/service_types?per_page=25", id, secret).await.map_err(|e| e.to_string())?);
    let mut plans = Vec::new();
    for (type_id, name) in types {
        let path = format!("/service_types/{}/plans?filter=future&order=sort_date&per_page={PLANS_PER_TYPE}", numeric(&type_id)?);
        let body = fetch::pco(&path, id, secret).await.map_err(|e| e.to_string())?;
        plans.extend(pco::plan_summaries(&body, &type_id, &name));
    }
    plans.sort_by_key(|p| p.scheduled_at_ms.unwrap_or(i64::MAX));
    Ok(plans)
}

#[tauri::command]
pub async fn pco_plan(app: tauri::AppHandle, service_type_id: String, plan_id: String) -> Result<Plan, String> {
    let saved = connected(&app)?;
    let (id, secret) = saved.pair().ok_or("Connect Planning Center first.")?;
    let base = format!("/service_types/{}/plans/{}", numeric(&service_type_id)?, numeric(&plan_id)?);
    let head = fetch::pco(&base, id, secret).await.map_err(|e| e.to_string())?;
    let items = fetch::pco(&format!("{base}/items?include=song,arrangement&per_page=100"), id, secret).await.map_err(|e| e.to_string())?;
    pco::plan(&head, &items).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_plan_url(address: String, token: Option<String>) -> Result<String, String> {
    fetch::url(&address, token.as_deref()).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn check_references(references: Vec<String>) -> Vec<Option<String>> {
    references.iter().map(|r| references::canonical(r)).collect()
}
