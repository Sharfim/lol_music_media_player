use rusqlite::{Result, params};
use super::{WorkWithDataBase, SongPlayist};

impl WorkWithDataBase {
    pub fn create_new_song_playlist(
        &self, 
        song_id: i64,
        playlist_id: i64, 
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                INSERT INTO songs_playlists (song_id, playlist_id),
                VALUES (?1, ?2)
            ",
            params![song_id, playlist_id],
        )?;
        Ok(())
    }

    pub fn get_all_songs_playlists(&self) -> Result<Vec<SongPlaylist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT song_playlist_id, song_id, playlist_id FROM songs_playlists",
        )?;

        let songs_playlists = stmt
            .query_map([], |row| {
                Ok(SongPlaylist {
                    song_playlist_id: row.get(0)?,
                    song_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<SongPlaylist>, _>>()?;

        Ok(songs_playlists)
    }

    pub fn get_song_playlist_with_help_song_playlist_id(
        &self,
        song_playlist_id: i64,
    ) -> Result<SongPlayist, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_playlist_id, song_id, playlist_id 
                FROM songs_playlists 
                WHERE song_playlist_id = ?1
            ",
        )?;

        let song_playlist = stmt
            .query_row(params![song_playlist_id], |row| {
                Ok(SongPlayist {
                    song_playlist_id: row.get(0)?,
                    song_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?;

        Ok(song_playlist)
    }

    pub fn get_songs_playlists_with_help_song_id(
        &self,
        song_id: i64,
    ) -> Result<Vec<SongPlayist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_playlist_id, song_id, playlist_id 
                FROM songs_playlists
                WHERE song_id = ?1
            ",
        )?;

        let songs_playlists = stmt
            .query_map(params![song_id], |row| {
                Ok(SongPlaylist {
                    song_playlist_id: row.get(0)?,
                    song_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<SongPlaylist>, _>>()?;

        Ok(songs_playlists)
    }

    pub fn get_songs_playlists_with_help_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<Vec<SongPlayist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_playlist_id, song_id_playlist_id
                FROM songs_playlists
                WHERE playlist_id = ?1
            ",
        )?;

        let songs_playlists = stmt
            .query_map([params![playlist_id]], |row| {
                Ok(SongPlayist {
                    song_playlist_id: row.get(0)?,
                    song_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<SongPlayist>, _>>()?;

        Ok(songs_playlists)
    }

    pub fn delete_song_playlists_with_song_playlist_id(
        &self,
        song_playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM songs_playlists
                WHERE song_playlist_id = ?1
            ",
            params![song_playlist_id],
        )?;
        Ok(())
    }

    pub fn delete_songs_playlists_with_song_id(
        &self,
        song_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM songs_playlists
                WHERE song_id = ?1
            ",
            params![song_id],
        )?;
        Ok(())
    }

    pub fn delete_songs_playlists_with_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM songs_playlists
                WHERE playlist_id = ?1
            ",
            params![playlist_id],
        )?;
        Ok(())
    }
}