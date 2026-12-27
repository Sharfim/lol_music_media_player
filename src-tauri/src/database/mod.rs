use rusqlite::{Connection, Result};

#[derive(Debug)]
pub struct Author {
    pub author_id: i64,
    pub author_name: String,
    pub cover: String,
}

#[derive(Debug)]
pub struct Song {
    pub song_id: i64,
    pub song_name: String,
    pub author_id: i64,
    pub cover: String,
    pub song_src: String,
}

#[derive(Debug)]
pub struct Playlist {
    pub playlist_id: i64,
    pub playlist_name: String,
    pub cover: String,
}

#[derive(Debug)]
pub struct SongPlaylist {
    pub song_playlit_id: i64,
    pub song_id: i64,
    pub playlist_id: i64,
}

#[derive(Debug)]
pub struct Tag {
    pub tag_id: i64,
    pub tag_name: String,
}

#[derive(Debug)]
pub struct TagSong {
    pub tag_song_id: i64,
    pub tag_id: i64,
    pub song_id: i64,
}

#[derive(Debug)]
pub struct TagAuthor {
    pub tag_author_id: i64,
    pub tag_id: i64,
    pub author_id: i64,
}

#[derive(Debug)]
pub struct TagPlaylist {
    pub tag_playlist_id: i64,
    pub tag_id: i64,
    pub playlist_id: i64,
}

#[derive(Debug)]
pub struct WorkWithDataBase {
    pub conn: Connection,
}

impl WorkWithDataBase {
    pub fn new(src_database: &str) -> Result<WorkWithDataBase, rusqlite::Error> {
        let conn = Connection::open(src_database)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let db = WorkWithDataBase { conn };
        db.create_tables()?;

        Ok(db)
    }

    fn create_tables(&self) -> Result<(), rusqlite::Error> {
        self.conn.execute_batch(
            "
CREATE TABLE IF NOT EXISTS authors (
    author_id INTEGER PRIMARY KEY AUTOINCREMENT,
    author_name TEXT NOT NULL DEFAULT 'unknown',
    cover TEXT NOT NULL DEFAULT 'unknown'
);

CREATE TABLE IF NOT EXISTS songs (
    song_id INTEGER PRIMARY KEY AUTOINCREMENT,
    song_name TEXT NOT NULL DEFAULT 'song',
    author_id INTEGER NOT NULL DEFAULT 0,
    cover TEXT NOT NULL DEFAULT 'unknown',
    song_src TEXT NOT NULL,
    FOREIGN KEY (author_id) REFERENCES authors (author_id) ON DELETE SET DEFAULT
);

CREATE TABLE IF NOT EXISTS playlists (
    playlist_id INTEGER PRIMARY KEY AUTOINCREMENT,
    playlist_name TEXT NOT NULL DEFAULT 'playlist',
    cover TEXT NOT NULL DEFAULT 'unknown'
);

--TODO: это поправить
CREATE TABLE IF NOT EXISTS songs_playlists (
    song_playlist_id PRIMARY KEY,
    song_id INTEGER NOT NULL,
    playlist_id INTEGER NOT NULL,
    UNIQUE (song_id, playlist_id),
    FOREIGN KEY (song_id) REFERENCES songs (song_id) ON DELETE CASCADE,
    FOREIGN KEY (playlist_id) REFERENCES playlists (playlist_id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS tags (
    tag_id INTEGER PRIMARY KEY AUTOINCREMENT,
    tag_name TEXT NOT NULL DEFAULT 'unknown'
);

CREATE TABLE IF NOT EXISTS tags_songs (
    tag_song_id INTEGER PRIMARY KEY AUTOINCREMENT,
    tag_id INTEGER NOT NULL,
    song_id INTEGER NOT NULL,
    UNIQUE (tag_id, song_id),
    FOREIGN KEY (song_id) REFERENCES songs (song_id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags (tag_id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS tags_authors (
    tag_author_id INTEGER PRIMARY KEY AUTOINCREMENT,
    tag_id INTEGER NOT NULL,
    author_id INTEGER NOT NULL,
    UNIQUE (tag_id, author_id),
    FOREIGN KEY (author_id) REFERENCES authors (author_id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags (tag_id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS tags_playlists (
    tag_playlist_id INTEGER PRIMARY KEY AUTOINCREMENT,
    tag_id INTEGER NOT NULL,
    playlist_id INTEGER NOT NULL,
    UNIQUE (tag_id, playlist_id),
    FOREIGN KEY (playlist_id) REFERENCES playlists (playlist_id) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags (tag_id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO authors (author_id, author_name) VALUES (0, 'unknown');
INSERT OR IGNORE INTO songs (song_id, song_name, author_id, song_src) VALUES (0, 'unknown', 0, 'unknown');
INSERT OR IGNORE INTO playlists (playlist_id, playlist_name) VALUES (0, 'unknown');
",
        )?;
        Ok(())
    }
}

mod authors;
mod playlists;
mod songs;
mod tags;
mod tags_authors;
mod tags_playlists;
mod tags_songs;
