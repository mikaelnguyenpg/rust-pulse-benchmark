// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::sync::Mutex;

use pulse_core::{Particle, Simulation};
use tauri::State;

struct AppState(Mutex<Simulation>);

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_next_frame(state: State<'_, AppState>) -> Vec<Particle> {
    let mut sim = state.0.lock().unwrap();
    sim.update();
    sim.particles.clone()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // .plugin(tauri_plugin_opener::init())
        .manage(AppState(Mutex::new(Simulation::new(10000, 800.0, 600.0))))
        .invoke_handler(tauri::generate_handler![get_next_frame])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
