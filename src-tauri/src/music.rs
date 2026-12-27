use std::sync::{mpsc, Mutex};
use std::fs::File;
use tauri::{State, Manager};
use rodio::{Decoder, DeviceSinkBuilder, Player};
// Это будет храниться в Tauri State. Тут только "пульт" (Sender),
// а сам "телевизор" (DeviceSinkBuilder) будет жить в другом потоке.
pub struct AudioState {
    pub sender: Mutex<mpsc::Sender<AudioCommand>>,
}

// Это команды, которые мы будем посылать в аудио-поток
pub enum AudioCommand {
    Append(String),
    Pause,
    Play,
    PlayFollowingTrack,
    Stop,
    SetVolume(f32),
}

#[tauri::command]
pub fn append_track(path: String, state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::Append(path)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn pause_track(state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::Pause).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn play_track(state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::Play).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn play_following_track(state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::PlayFollowingTrack).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn stop_track(state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::Stop).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_volume(volume: f32, state: State<'_, AudioState>) -> Result<(), String> {
    let sender = state.sender.lock().map_err(|e| e.to_string())?;
    sender.send(AudioCommand::SetVolume(volume)).map_err(|e| e.to_string())
}



pub fn music_thread(rx_audio: mpsc::Receiver<AudioCommand>) {
    std::thread::spawn(move || {
        let sink_handle = DeviceSinkBuilder::open_default_sink().unwrap();
        let player = Player::connect_new(&sink_handle.mixer());

        for cmd in rx_audio {
            match cmd {
                AudioCommand::Append(path) => {
                    if let Ok(file) = File::open(&path) {
                        if let Ok(source) = Decoder::new(file) {
                            player.append(source);
                        } else {
                            eprintln!("Не удалось декодировать: {}", path);
                        }
                    } else {
                        eprintln!("Файл не найден: {}", path);
                    }
                }
                AudioCommand::Pause => player.pause(),
                AudioCommand::Play => player.play(),
                AudioCommand::PlayFollowingTrack => player.skip_one(),
                AudioCommand::Stop => player.stop(),
                AudioCommand::SetVolume(v) => player.set_volume(v),
            }
        }
    });
}