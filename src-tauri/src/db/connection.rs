use crate::error::Result;
use rusqlite::Connection;
use std::path::Path;

pub fn create_connection(path: &str) -> Result<Connection> {
    let path = Path::new(path);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| {
            crate::error::GargoyleError::Schema(format!(
                "failed to create database directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
        PRAGMA busy_timeout = 5000;
    ",
    )?;
    Ok(conn)
}

pub fn create_memory_connection() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA foreign_keys = ON;
    ",
    )?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_missing_database_parent_directories() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("nested").join("data").join("gargoyle.db");
        let connection = create_connection(path.to_str().unwrap()).unwrap();
        connection
            .execute("CREATE TABLE smoke_test (id INTEGER)", [])
            .unwrap();
        assert!(path.exists());
    }

    #[test]
    fn enables_integrity_and_concurrency_pragmas() {
        let connection = create_memory_connection().unwrap();
        let foreign_keys: i64 = connection
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);
    }
}
