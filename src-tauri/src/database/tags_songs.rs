use super::{TagSong, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_tag_song(&self, tag_id: i64, song_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                INSERT INTO tags_songs (tag_id, song_id),
                VALUES (?1, ?2)
            ",
            params![tag_id, song_id],
        )?;
        Ok(())
    }

    pub fn get_all_tags_songs(&self) -> Result<Vec<TagSong>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT tag_song_id, tag_id, song_id FROM tags_songs")?;

        let tags_songs = stmt
            .query_map([], |row| {
                Ok(TagSong {
                    tag_song_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    song_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagSong>, _>>()?;

        Ok(tags_songs)
    }

    pub fn get_tag_song_with_help_tag_song_id(
        &self,
        tag_song_id: i64,
    ) -> Result<TagSong, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_song_id, tag_id, song_id
                FROM tags_songs
                WHERE tag_song_id = ?1",
        )?;

        let tag_song = stmt.query_row(params![tag_song_id], |row| {
            Ok(TagSong {
                tag_song_id: row.get(0)?,
                tag_id: row.get(1)?,
                song_id: row.get(2)?,
            })
        })?;

        Ok(tag_song)
    }

    pub fn get_tags_songs_with_help_tag_id(
        &self,
        tag_id: i64,
    ) -> Result<Vec<TagSong>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_id, song_id
                FROM tags_songs
                WHERE tag_id = ?1",
        )?;

        let tags_songs = stmt
            .query_map(params![tag_id], |row| {
                Ok(TagSong {
                    tag_song_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    song_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagSong>, _>>()?;

        Ok(tags_songs)
    }

    pub fn get_tags_songs_with_help_song_id(
        &self,
        song_id: i64,
    ) -> Result<Vec<TagSong>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_id, song_id
                FROM tags_songs
                WHERE song_id = ?1",
        )?;

        let tags_songs = stmt
            .query_map(params![song_id], |row| {
                Ok(TagSong {
                    tag_song_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    song_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagSong>, _>>()?;

        Ok(tags_songs)
    }

    pub fn delete_tag_song_with_tag_song_id(
        &self,
        tag_song_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_songs
                WHERE tag_song_id = ?1
            ",
            params![tag_song_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_songs_with_tag_id(&self, tag_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_songs
                WHERE tag_id = ?1
            ",
            params![tag_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_songs_with_song_id(&self, song_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_songs
                WHERE song_id = ?1
            ",
            params![song_id],
        )?;
        Ok(())
    }
}
