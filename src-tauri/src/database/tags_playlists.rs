use super::{TagPlaylist, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_tag_playlist(
        &self,
        tag_id: i64,
        playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                INSERT INTO tags_playlists (tag_id, playlist_id),
                VALUES (?1, ?2)
            ",
            params![tag_id, playlist_id],
        )?;
        Ok(())
    }

    pub fn get_all_tags_playlists(&self) -> Result<Vec<TagPlaylist>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT tag_playlist_id, tag_id, playlist_id FROM tags_playlists")?;

        let tags_playlists = stmt
            .query_map([], |row| {
                Ok(TagPlaylist {
                    tag_playlist_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagPlaylist>, _>>()?;

        Ok(tags_playlists)
    }

    pub fn get_tag_playlist_with_help_tag_playlist_id(
        &self,
        tag_playlist_id: i64,
    ) -> Result<TagPlaylist, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_playlist_id, tag_id, playlist_id 
                FROM tags_playlists 
                WHERE tag_playlist_id = ?1
            ",
        )?;

        let tag_playlist = stmt.query_row(params![tag_playlist_id], |row| {
            Ok(TagPlaylist {
                tag_playlist_id: row.get(0)?,
                tag_id: row.get(1)?,
                playlist_id: row.get(2)?,
            })
        })?;

        Ok(tag_playlist)
    }

    pub fn get_tags_playlists_with_help_tag_id(
        &self,
        tag_id: i64,
    ) -> Result<Vec<TagPlaylist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_playlist_id, tag_id, playlist_id 
                FROM tags_playlists
                WHERE tag_id = ?1
            ",
        )?;

        let tags_playlists = stmt
            .query_map(params![tag_id], |row| {
                Ok(TagPlaylist {
                    tag_playlist_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagPlaylist>, _>>()?;

        Ok(tags_playlists)
    }

    pub fn get_tags_playlists_with_help_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<Vec<TagPlaylist>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_playlist_id, tag_id_playlist_id
                FROM tags_playlists
                WHERE playlist_id = ?1
            ",
        )?;

        let tags_playlists = stmt
            .query_map(params![playlist_id], |row| {
                Ok(TagPlaylist {
                    tag_playlist_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    playlist_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagPlaylist>, _>>()?;

        Ok(tags_playlists)
    }

    pub fn delete_tag_playlists_with_tag_playlist_id(
        &self,
        tag_playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_playlists
                WHERE tag_playlist_id = ?1
            ",
            params![tag_playlist_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_playlists_with_tag_id(&self, tag_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_playlists
                WHERE tag_id = ?1
            ",
            params![tag_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_playlists_with_playlist_id(
        &self,
        playlist_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_playlists
                WHERE playlist_id = ?1
            ",
            params![playlist_id],
        )?;
        Ok(())
    }
}
