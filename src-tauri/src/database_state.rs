use crate::database;
use std::sync::{mpsc, Mutex};
use std::fs::File;
use tauri::{State, Manager};

pub struct DataBaseState {
    pub sender: Mutex<mpsc::Sender<DataBaseCommand>>,
}

pub enum DataBaseCommand {
    NewDataBase{
        path: String,
        reply: mpsc::Sender<DataBaseStruct>,
    },
}

pub enum DataBaseStruct {
    DataBaseOk,
    DataBaseErr(String),
    Song(database::Song),
    Songs(Vec<database::Song>),
    Author(database::Author),
    Authors(Vec<database::Author>),
    Playlist(database::Playlist),
    Playlists(Vec<database::Playlist>),
    SongPlaylist(database::SongPlaylist),
    SongsPlaylists(Vec<database::SongPlaylist>),
    Tag(database::Tag),
    Tags(Vec<database::Tag>),
    TagSong(database::TagSong),
    TagsSongs(Vec<database::TagSong>),
    TagAuthor(database::TagAuthor),
    TagsAuthors(Vec<database::TagAuthor>),
    TagPlaylist(database::TagAuthor),
    TagsPlaylists(Vec<database::TagAuthor>),
}

#[tauri::command]
pub fn new_database(
    path: String, 
    state: State<'_, DataBaseState>
) -> Result<(), String> {
    let (reply_tx, reply_rx) = mpsc::channel();

    let sender = state.sender.lock().map_err(|e| e.to_string())?;

    sender
        .send(DataBaseCommand::NewDataBase {
            path: path,
            reply: reply_tx,
        })
        .map_err(|e| e.to_string())?;

    match reply_rx.recv() {
        Ok(database_struct) => {
            match database_struct {
                DataBaseStruct::DataBaseOk => {
                    return Ok(());
                }   

                DataBaseStruct::DataBaseErr(error) => {
                    return Err(error);
                }

                _ => { return Ok(()) }
            }
        }

        Err(recv_err) => {
            eprintln!("Ошибка канала связи: {}", recv_err);
            return Err(recv_err.to_string());
        }
    }
}

pub fn database_thread(rx_database: mpsc::Receiver<DataBaseCommand>) {
    std::thread::spawn(move || {
        let mut db: Option<database::WorkWithDataBase> = None;

        for cmd in rx_database {
            match cmd {
                DataBaseCommand::NewDataBase { path, reply } => {
                    match database::WorkWithDataBase::new(&path) {
                        Ok(test_db) => {
                            db = Some(test_db);
                            let _ = reply.send(DataBaseStruct::DataBaseOk);
                        }
                        Err(error) => {
                            let _ = reply.send(DataBaseStruct::DataBaseErr(error.to_string()));
                        }
                    }
                }
            }
        }
    });
}