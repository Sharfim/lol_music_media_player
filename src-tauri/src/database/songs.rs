use super::{Song, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_song(
        &self,
        song_name: &str,
        author_id: i64,
        cover: &str,
        song_src: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO songs (song_name, author_id, cover, song_src) VALUES (?1, ?2, ?3, ?4)",
            params![song_name, author_id, cover, song_src],
        )?;
        Ok(())
    }

    pub fn get_all_songs(&self) -> Result<Vec<Song>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_id, song_name, author_id, cover, song_src 
                FROM songs",
        )?;

        let songs = stmt
            .query_map([], |row| {
                Ok(Song {
                    song_id: row.get(0)?,
                    song_name: row.get(1)?,
                    author_id: row.get(2)?,
                    cover: row.get(3)?,
                    song_src: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<Song>, _>>()?;

        Ok(songs)
    }

    pub fn get_song_with_help_song_id(&self, song_id: i64) -> Result<Song, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_id, song_name, author_id, cover, song_src 
                FROM songs
                WHERE song_id = ?1
            ",
        )?;

        let song = stmt.query_row(params![song_id], |row| {
            Ok(Song {
                song_id: row.get(0)?,
                song_name: row.get(1)?,
                author_id: row.get(2)?,
                cover: row.get(3)?,
                song_src: row.get(4)?,
            })
        })?;

        Ok(song)
    }

    pub fn get_songs_with_help_song_name(
        &self,
        song_name: &str,
    ) -> Result<Vec<Song>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_id, song_name, author_id, cover, song_src 
                FROM songs
                WHERE song_name = ?1
            ",
        )?;

        let songs = stmt
            .query_map(params![song_name], |row| {
                Ok(Song {
                    song_id: row.get(0)?,
                    song_name: row.get(1)?,
                    author_id: row.get(2)?,
                    cover: row.get(3)?,
                    song_src: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<Song>, _>>()?;

        Ok(songs)
    }

    pub fn get_songs_with_help_author_id(
        &self,
        author_id: i64,
    ) -> Result<Vec<Song>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_id, song_name, author_id, cover, song_src 
                FROM songs
                WHERE author_id = ?1
            ",
        )?;

        let songs = stmt
            .query_map(params![author_id], |row| {
                Ok(Song {
                    song_id: row.get(0)?,
                    song_name: row.get(1)?,
                    author_id: row.get(2)?,
                    cover: row.get(3)?,
                    song_src: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<Song>, _>>()?;

        Ok(songs)
    }

    pub fn get_songs_with_help_cover(&self, cover: &str) -> Result<Vec<Song>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT song_id, song_name, author_id, cover, song_src 
                FROM songs
                WHERE cover = ?1
            ",
        )?;

        let songs = stmt
            .query_map(params![cover], |row| {
                Ok(Song {
                    song_id: row.get(0)?,
                    song_name: row.get(1)?,
                    author_id: row.get(2)?,
                    cover: row.get(3)?,
                    song_src: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<Song>, _>>()?;

        Ok(songs)
    }

    pub fn update_song_name_of_song(
        &self,
        song_id: i64,
        song_name: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE songs SET song_name = ?1 WHERE song_id = ?2",
            params![song_name, song_id],
        )?;
        Ok(())
    }

    pub fn update_author_id_of_song(
        &self,
        song_id: i64,
        author_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE songs SET author_id = ?1 WHERE song_id = ?2",
            params![author_id, song_id],
        )?;
        Ok(())
    }

    pub fn update_cover_of_song(&self, song_id: i64, cover: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE songs SET cover = ?1 WHERE song_id = ?2",
            params![cover, song_id],
        )?;
        Ok(())
    }

    pub fn update_song_src_of_song(
        &self,
        song_id: i64,
        song_src: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE songs SET song_src = ?1 WHERE song_id = ?2",
            params![song_src, song_id],
        )?;
        Ok(())
    }

    pub fn delete_song_with_help_song_id(&self, song_id: i64) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM songs WHERE song_id = ?1", params![song_id])?;
        Ok(())
    }

    pub fn delete_songs_with_help_song_name(&self, song_name: &str) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM songs WHERE song_name = ?1", params![song_name])?;
        Ok(())
    }

    pub fn delete_songs_with_help_author_id(&self, author_id: i64) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM songs WHERE author_id = ?1", params![author_id])?;
        Ok(())
    }

    pub fn delete_songs_with_help_cover(&self, cover: &str) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM songs WHERE cover = ?1", params![cover])?;
        Ok(())
    }
}
