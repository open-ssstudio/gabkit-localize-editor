use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, DbError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowWorkflow {
    pub table: String,
    pub key: String,
    pub language: String,
    pub status: String,
    pub comment: String,
    pub context: String,
    pub screenshot: String,
    pub updated_at: String,
}

pub struct LokateDb {
    conn: Connection,
}

impl LokateDb {
    pub fn open(workspace: impl AsRef<Path>) -> Result<Self> {
        let db_dir = workspace.as_ref().join(".lokate");
        std::fs::create_dir_all(&db_dir)?;
        let conn = Connection::open(db_dir.join("lokate.db"))?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    pub fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            create table if not exists row_workflow (
              table_key text not null,
              row_key text not null,
              language text not null,
              status text not null default 'Todo',
              comment text not null default '',
              context text not null default '',
              screenshot text not null default '',
              updated_at text not null,
              primary key (table_key, row_key, language)
            );

            create table if not exists package_history (
              package_id text primary key,
              kind text not null,
              language text not null,
              path text not null,
              created_at text not null
            );
            "#,
        )?;
        Ok(())
    }

    pub fn set_row_workflow(&self, workflow: &RowWorkflow) -> Result<()> {
        let updated_at = if workflow.updated_at.is_empty() {
            Utc::now().to_rfc3339()
        } else {
            workflow.updated_at.clone()
        };
        self.conn.execute(
            r#"
            insert into row_workflow
              (table_key, row_key, language, status, comment, context, screenshot, updated_at)
            values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            on conflict(table_key, row_key, language) do update set
              status = excluded.status,
              comment = excluded.comment,
              context = excluded.context,
              screenshot = excluded.screenshot,
              updated_at = excluded.updated_at
            "#,
            params![
                workflow.table,
                workflow.key,
                workflow.language,
                workflow.status,
                workflow.comment,
                workflow.context,
                workflow.screenshot,
                updated_at
            ],
        )?;
        Ok(())
    }

    pub fn get_row_workflow(&self, table: &str, key: &str, language: &str) -> Result<RowWorkflow> {
        let mut stmt = self.conn.prepare(
            r#"
            select table_key, row_key, language, status, comment, context, screenshot, updated_at
            from row_workflow
            where table_key = ?1 and row_key = ?2 and language = ?3
            "#,
        )?;
        let row = stmt.query_row(params![table, key, language], |row| {
            Ok(RowWorkflow {
                table: row.get(0)?,
                key: row.get(1)?,
                language: row.get(2)?,
                status: row.get(3)?,
                comment: row.get(4)?,
                context: row.get(5)?,
                screenshot: row.get(6)?,
                updated_at: row.get(7)?,
            })
        });

        match row {
            Ok(row) => Ok(row),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(RowWorkflow {
                table: table.to_string(),
                key: key.to_string(),
                language: language.to_string(),
                status: "Todo".to_string(),
                comment: String::new(),
                context: String::new(),
                screenshot: String::new(),
                updated_at: String::new(),
            }),
            Err(err) => Err(err.into()),
        }
    }

    pub fn record_package(
        &self,
        package_id: &str,
        kind: &str,
        language: &str,
        path: &str,
    ) -> Result<()> {
        self.conn.execute(
            r#"
            insert or replace into package_history
              (package_id, kind, language, path, created_at)
            values (?1, ?2, ?3, ?4, ?5)
            "#,
            params![package_id, kind, language, path, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }
}
