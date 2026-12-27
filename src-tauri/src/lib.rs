mod music;
mod database;
mod database_state;
use std::sync::{mpsc, Mutex};
use tauri::{State, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _mikha = "эта строка посвящается по приколу михе, она останется тут до конца времён";

    // 1. Создаём канал
    let (tx_audio, rx_audio) = mpsc::channel();
    let (tx_database, rx_database) = mpsc::channel();

    // 2. Запускаем аудио-поток
    
    music::music_thread(rx_audio);
    database_state::database_thread(rx_database); //отдаём владение

    // 3. Запускаем Tauri и передаём ему пульт (tx_audio)
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init()) // (это стандартный плагин Tauri, оставь если есть)
        .manage(music::AudioState { sender: Mutex::new(tx_audio) }) // <--- Кладём пульт в State
        .manage(database_state::DataBaseState { sender: Mutex::new(tx_database) })
        .invoke_handler(tauri::generate_handler![
            music::append_track,
            music::pause_track,
            music::play_track,
            music::stop_track,
            music::set_volume,
            music::play_following_track,
            database_state::new_database,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
