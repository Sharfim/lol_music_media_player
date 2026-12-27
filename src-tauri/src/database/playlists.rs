use super::{Playlist, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_playlist(
        &self,
        playlist_name: &str,
        cover: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO playlists (playlist_name, cover) VALUES (?1, ?2)",
            params![playlist_name, cover],
        )?;
        Ok(())
    }

    pub fn get_all_playlists(&self) -> Result<Vec<Playlist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
            SELECT playlist_id, playlist_name, cover 
            FROM playlists",
        )?;

        let playlists = stmt
            .query_map([], |row| {
                Ok(Playlist {
                    playlist_id: row.get(0)?,
                    playlist_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Playlist>, _>>()?;

        Ok(playlists)
    }

    pub fn get_playlist_with_help_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<Playlist, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT playlist_id, playlist_name, cover 
                FROM playlists
                WHERE playlist_id = ?1
            ",
        )?;

        let playlist = stmt.query_row(params![playlist_id], |row| {
            Ok(Playlist {
                playlist_id: row.get(0)?,
                playlist_name: row.get(1)?,
                cover: row.get(2)?,
            })
        })?;

        Ok(playlist)
    }

    pub fn get_playlists_with_help_playlist_name(
        &self,
        playlist_name: i64,
    ) -> Result<Vec<Playlist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT playlist_id, playlist_name, cover 
                FROM playlists
                WHERE playlist_name = ?1
            ",
        )?;

        let playlists = stmt
            .query_map(params![playlist_name], |row| {
                Ok(Playlist {
                    playlist_id: row.get(0)?,
                    playlist_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Playlist>, _>>()?;

        Ok(playlists)
    }

    pub fn get_playlists_with_help_cover(
        &self,
        cover: &str,
    ) -> Result<Vec<Playlist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT playlist_id, playlist_name, cover 
                FROM playlists
                WHERE cover = ?1
            ",
        )?;

        let playlists = stmt
            .query_map(params![cover], |row| {
                Ok(Playlist {
                    playlist_id: row.get(0)?,
                    playlist_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Playlist>, _>>()?;

        Ok(playlists)
    }

    pub fn update_playlist_name_of_playlist(
        &self,
        playlist_id: i64,
        playlist_name: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE playlists SET playlist_names = ?1 WHERE playlist_id = ?2",
            params![playlist_name, playlist_id],
        )?;
        Ok(())
    }

    pub fn update_cover_of_playlist(
        &self,
        playlist_id: i64,
        cover: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE playlists SET cover = ?1 WHERE playlist_id = ?2",
            params![cover, playlist_id],
        )?;
        Ok(())
    }

    pub fn delete_playlist_with_help_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM playlists WHERE playlist_id = ?1",
            params![playlist_id],
        )?;
        Ok(())
    }

    pub fn delete_playlists_with_help_playlist_name(
        &self,
        playlist_name: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM playlists WHERE playlist_name = ?1",
            params![playlist_name],
        )?;
        Ok(())
    }

    pub fn delete_playlists_with_help_cover(&self, cover: i64) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM playlists WHERE cover = ?1", params![cover])?;
        Ok(())
    }
}
