// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::sync::Mutex;

use pulse_core::{MetricsCollector, Particle, Simulation, SysStats};
use tauri::State;

struct AppState {
    sim: Mutex<Simulation>,
    collector: Mutex<MetricsCollector>,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_data(state: State<'_, AppState>) -> (Vec<Particle>, SysStats) {
    let mut sim = state.sim.lock().unwrap();
    let mut collector = state.collector.lock().unwrap();
    sim.update();
    (sim.particles.clone(), collector.collect())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            sim: Mutex::new(Simulation::new(2000, 800.0, 600.0)),
            collector: Mutex::new(MetricsCollector::new()),
        })
        .invoke_handler(tauri::generate_handler![get_data, greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
