use super::{Tag, WorkWithDataBase};
use rusqlite::{Result, params};

impl WorkWithDataBase {
    pub fn create_new_tag(&self, tag_name: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "
                INSERT INTO tags (tag_name)
                VALUES (?1)
            ",
            params![tag_name],
        )?;
        Ok(())
    }

    pub fn get_all_tags(&self) -> Result<Vec<Tag>, rusqlite::Error> {
        let mut stmt = self.conn.prepare("SELECT tag_id, tag_name FROM tags")?;

        let tags = stmt
            .query_map([], |row| {
                Ok(Tag {
                    tag_id: row.get(0)?,
                    tag_name: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<Tag>, _>>()?;

        Ok(tags)
    }

    pub fn get_tag_with_help_tag_id(&self, tag_id: i64) -> Result<Tag, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_id, tag_name
                FROM tags
                WHERE tag_id = ?1",
        )?;

        let tag = stmt.query_row(params![tag_id], |row| {
            Ok(Tag {
                tag_id: row.get(0)?,
                tag_name: row.get(1)?,
            })
        })?;

        Ok(tag)
    }

    pub fn get_tag_with_help_tag_name(&self, tag_name: &str) -> Result<Vec<Tag>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "
                SELECT tag_id, tag_name
                FROM tags
                WHERE tag_name = ?1",
        )?;

        let tags = stmt
            .query_map(params![tag_name], |row| {
                Ok(Tag {
                    tag_id: row.get(0)?,
                    tag_name: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<Tag>, _>>()?;

        Ok(tags)
    }

    pub fn update_tag_name_of_tag(
        &self,
        tag_id: i64,
        tag_name: &str,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "UPDATE tags SET tag_name = ?1 WHERE tag_id = ?1",
            params![tag_name, tag_id],
        )?;
        Ok(())
    }

    pub fn delete_tag_with_help_tag_id(&self, tag_id: i64) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM tags WHERE tag_id = ?1", params![tag_id])?;
        Ok(())
    }

    pub fn delete_tag_with_help_tag_name(&self, tag_name: &str) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM tags WHERE tag_name = ?1", params![tag_name])?;
        Ok(())
    }
}
