use super::{TagAuthor, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_tag_author(
        &self,
        tag_id: i64,
        author_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                INSERT INTO tags_authors (tag_id, author_id),
                VALUES (?1, ?2)
            ",
            params![tag_id, author_id],
        )?;
        Ok(())
    }

    pub fn get_all_tags_authors(&self) -> Result<Vec<TagAuthor>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT tag_author_id, tag_id, author_id FROM tags_authors")?;

        let tags_authors = stmt
            .query_map([], |row| {
                Ok(TagAuthor {
                    tag_author_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    author_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagAuthor>, _>>()?;

        Ok(tags_authors)
    }

    pub fn get_tag_author_with_help_tag_author_id(
        &self,
        tag_author_id: i64,
    ) -> Result<TagAuthor, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_author_id, tag_id, author_id 
                FROM tags_authors 
                WHERE tag_author_id = ?1
            ",
        )?;

        let tag_author = stmt.query_row(params![tag_author_id], |row| {
            Ok(TagAuthor {
                tag_author_id: row.get(0)?,
                tag_id: row.get(1)?,
                author_id: row.get(2)?,
            })
        })?;

        Ok(tag_author)
    }

    pub fn get_tags_authors_with_help_tag_id(
        &self,
        tag_id: i64,
    ) -> Result<Vec<TagAuthor>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_author_id, tag_id, author_id 
                FROM tags_authors
                WHERE tag_id = ?1
            ",
        )?;

        let tags_authors = stmt
            .query_map(params![tag_id], |row| {
                Ok(TagAuthor {
                    tag_author_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    author_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagAuthor>, _>>()?;

        Ok(tags_authors)
    }

    pub fn get_tags_authors_with_help_author_id(
        &self,
        author_id: i64,
    ) -> Result<Vec<TagAuthor>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_author_id, tag_id_author_id
                FROM tags_authors
                WHERE author_id = ?1
            ",
        )?;

        let tags_authors = stmt
            .query_map(params![author_id], |row| {
                Ok(TagAuthor {
                    tag_author_id: row.get(0)?,
                    tag_id: row.get(1)?,
                    author_id: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TagAuthor>, _>>()?;

        Ok(tags_authors)
    }

    pub fn delete_tag_authors_with_tag_author_id(
        &self,
        tag_author_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_authors
                WHERE tag_author_id = ?1
            ",
            params![tag_author_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_authors_with_tag_id(&self, tag_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_authors
                WHERE tag_id = ?1
            ",
            params![tag_id],
        )?;
        Ok(())
    }

    pub fn delete_tags_authors_with_author_id(
        &self,
        author_id: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                DELETE FROM tags_authors
                WHERE author_id = ?1
            ",
            params![author_id],
        )?;
        Ok(())
    }
}
