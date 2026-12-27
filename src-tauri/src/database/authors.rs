use super::{Author, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_author(&self, author_name: &str, cover: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO authors (author_name, cover) VALUES (?1, ?2)",
            params![author_name, cover],
        )?;
        Ok(())
    }

    pub fn get_all_authors(&self) -> Result<Vec<Author>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
            SELECT author_id, author_name, cover 
            FROM authors",
        )?;

        let authors = stmt
            .query_map([], |row| {
                Ok(Author {
                    author_id: row.get(0)?,
                    author_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Author>, _>>()?;

        Ok(authors)
    }

    pub fn get_author_with_help_author_id(
        &self,
        author_id: i64,
    ) -> Result<Author, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT author_id, author_name, cover 
                FROM authors
                WHERE author_id = ?1
            ",
        )?;

        let author = stmt.query_row(params![author_id], |row| {
            Ok(Author {
                author_id: row.get(0)?,
                author_name: row.get(1)?,
                cover: row.get(2)?,
            })
        })?;

        Ok(author)
    }

    pub fn get_authors_with_help_author_name(
        &self,
        author_name: i64,
    ) -> Result<Vec<Author>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT author_id, author_name, cover 
                FROM authors
                WHERE author_name = ?1
            ",
        )?;

        let authors = stmt
            .query_map(params![author_name], |row| {
                Ok(Author {
                    author_id: row.get(0)?,
                    author_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Author>, _>>()?;

        Ok(authors)
    }

    pub fn get_authors_with_help_cover(&self, cover: &str) -> Result<Vec<Author>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT author_id, author_name, cover 
                FROM authors
                WHERE cover = ?1
            ",
        )?;

        let authors = stmt
            .query_map(params![cover], |row| {
                Ok(Author {
                    author_id: row.get(0)?,
                    author_name: row.get(1)?,
                    cover: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<Author>, _>>()?;

        Ok(authors)
    }

    pub fn update_author_name_of_author(
        &self,
        author_id: i64,
        author_name: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE authors SET author_names = ?1 WHERE author_id = ?2",
            params![author_name, author_id],
        )?;
        Ok(())
    }

    pub fn update_cover_of_author(
        &self,
        author_id: i64,
        cover: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE authors SET cover = ?1 WHERE author_id = ?2",
            params![cover, author_id],
        )?;
        Ok(())
    }

    pub fn delete_author_with_help_author_id(&self, author_id: i64) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM authors WHERE author_id = ?1",
            params![author_id],
        )?;
        Ok(())
    }

    pub fn delete_authors_with_help_author_name(
        &self,
        author_name: i64,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM authors WHERE author_name = ?1",
            params![author_name],
        )?;
        Ok(())
    }

    pub fn delete_authors_with_help_cover(&self, cover: i64) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM authors WHERE cover = ?1", params![cover])?;
        Ok(())
    }
}
