use rusqlite::{Connection, Result};
use std::path::PathBuf;

use super::models::*;

pub fn get_db_path() -> PathBuf {
    #[cfg(not(debug_assertions))]
    {
        use {directories::ProjectDirs, std::fs};

        let proj_dirs = ProjectDirs::from("ns_com", "ns_org", "nagarestar").expect("Path failed");
        let data_dir = proj_dirs.data_dir();
        fs::create_dir_all(data_dir).expect("faild to create dirctories");
        data_dir.join("data.db")
    }
    #[cfg(debug_assertions)]
    {
        PathBuf::from("test.db")
    }
}

pub fn setup_db(data_path: PathBuf) -> Result<Connection> {
    let conn = Connection::open(data_path)?;
    conn.execute("PRAGMA foreign_keys = ON;", [])?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS do (
            id INTEGER PRIMARY KEY,
            timestamp TEXT NOT NULL,
            title TEXT NOT NULL
        )",
        (),
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS memo_pool (
            id INTEGER PRIMARY KEY,
            do_id INTEGER,
            timestamp TEXT NOT NULL,
            content TEXT NOT NULL,

            FOREIGN KEY (do_id) REFERENCES do(id) ON DELETE CASCADE
        )",
        (),
    )?;

    Ok(conn)
}

pub fn add_memo(
    conn: &Connection,
    do_id: Option<i32>,
    timestamp: String,
    content: String,
) -> Result<()> {
    conn.execute(
        "INSERT INTO memo_pool (do_id, timestamp, content) VALUES (?1, ?2, ?3)",
        (do_id, timestamp, content),
    )?;
    Ok(())
}

pub fn get_pool(conn: &Connection) -> Result<Vec<Memo>> {
    let mut stmt =
        conn.prepare("SELECT id, do_id, timestamp, content FROM memo_pool ORDER BY timestamp ASC")?;
    let pool_iter = stmt.query_map([], |row| {
        Ok(Memo {
            id: row.get(0)?,
            do_id: row.get(1)?,
            timestamp: row.get(2)?,
            content: row.get(3)?,
        })
    })?;
    let pool: Result<Vec<Memo>> = pool_iter.collect();
    pool
}

pub fn delete_memo(conn: &Connection, id: i32) -> Result<()> {
    conn.execute("DELETE FROM memo_pool WHERE id = (?1)", (id,))?;
    Ok(())
}
pub fn delete_all_memo(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM memo_pool;", [])?;
    Ok(())
}
//before
pub fn delete_do(conn: &Connection, id: i32) -> Result<()> {
    conn.execute("DELETE FROM do WHERE id = (?1)", (id,))?;
    Ok(())
}
