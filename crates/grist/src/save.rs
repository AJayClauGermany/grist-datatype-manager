//! Saves changed choices. The only place that writes to a document, see DATA-002.

use std::{
    fs::{self, File},
    io,
    path::Path,
    time::Duration,
};

use app_core::{Change, ChangeError, Document};
use jiff::ZonedDateTime;
use rusqlite::{
    Connection, OpenFlags, TransactionBehavior,
    backup::Backup,
    hooks::{AuthAction, AuthContext, Authorization},
};
use serde::{Deserialize, Serialize};

use crate::{
    read::{OpenError, open, read_from},
    usage::is_open_elsewhere,
};

const COLUMNS: &str = "_grist_Tables_column";
const FIELDS: &str = "_grist_Views_section_field";
const OPTIONS: &str = "widgetOptions";

/// A saved document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct Saved {
    /// The name of the copy without the changes, in the same folder.
    pub backup: String,
}

/// Why nothing was saved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "_tag")]
pub enum SaveError {
    /// Another program would overwrite the changes.
    #[error("another program has the document open; close it there first")]
    OpenElsewhere,
    /// The document does not allow the changes any more.
    #[error("{reason}")]
    Refused {
        /// Which one, and why.
        reason: ChangeError,
    },
    /// The document cannot be opened any more.
    #[error("{reason}")]
    CannotOpen {
        /// Why.
        reason: OpenError,
    },
    /// The file or the copy cannot be written.
    #[error("the document cannot be saved: {message}")]
    Failed {
        /// What went wrong.
        message: String,
    },
}

impl From<OpenError> for SaveError {
    fn from(reason: OpenError) -> Self {
        Self::CannotOpen { reason }
    }
}

impl From<ChangeError> for SaveError {
    fn from(reason: ChangeError) -> Self {
        Self::Refused { reason }
    }
}

impl From<rusqlite::Error> for SaveError {
    fn from(error: rusqlite::Error) -> Self {
        tracing::warn!(?error, "saving a document failed");
        Self::Failed {
            message: error.to_string(),
        }
    }
}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        tracing::warn!(?error, "saving a document failed");
        Self::Failed {
            message: error.to_string(),
        }
    }
}

/// Makes these changes to what is in the file now, after copying it.
///
/// # Errors
///
/// Fails if a change is not possible any more, or if another program has the file open. The file is
/// as before then.
#[tracing::instrument(skip_all)]
pub fn save(path: &Path, changes: &[Change]) -> Result<Saved, SaveError> {
    if !path.is_file() {
        return Err(OpenError::Missing.into());
    }
    if is_open_elsewhere(path)? {
        return Err(SaveError::OpenElsewhere);
    }
    let mut connection = open_for_choices(path)?;
    // Nobody else can write from here on. Dropping it takes back everything.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let before = read_from(&transaction, path)?;
    let after = before.apply(changes)?;
    let backup = back_up(path)?;
    let result = write(&transaction, &before, &after)
        .and_then(|()| Ok(transaction.commit()?))
        .map(|()| Saved {
            backup: backup.clone(),
        });
    if result.is_err() {
        // Nothing has changed, so the copy is of no use.
        fs::remove_file(path.with_file_name(backup))?;
    }
    result
}

/// Opens a document in a way that allows nothing but reading it, and changing options.
fn open_for_choices(path: &Path) -> Result<Connection, SaveError> {
    let mut connection = open(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    connection.authorizer(Some(authorize))?;
    Ok(connection)
}

/// SQLite asks this before it does anything.
fn authorize(context: AuthContext<'_>) -> Authorization {
    let is_allowed = matches!(
        context.action,
        AuthAction::Select
            | AuthAction::Read { .. }
            | AuthAction::Function { .. }
            | AuthAction::Transaction { .. }
            | AuthAction::Update {
                table_name: COLUMNS | FIELDS,
                column_name: OPTIONS,
            }
    );
    if is_allowed {
        Authorization::Allow
    } else {
        Authorization::Deny
    }
}

/// Copies the document, and returns the name of the copy.
fn back_up(path: &Path) -> Result<String, SaveError> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let time = ZonedDateTime::now().strftime("%Y-%m-%d %H.%M.%S");
    let name = format!("{name} (backup {time}).grist");
    let copy = path.with_file_name(&name);
    // Fails if there is one already, instead of overwriting it.
    File::create_new(&copy)?;
    fs::set_permissions(&copy, fs::metadata(path)?.permissions())?;
    // SQLite also copies what it keeps in another file next to it.
    let from = open(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut to = Connection::open_with_flags(&copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    Backup::new(&from, &mut to)?.run_to_completion(1000, Duration::ZERO, None)?;
    Ok(name)
}

/// Writes all options that are different.
fn write(connection: &Connection, before: &Document, after: &Document) -> Result<(), SaveError> {
    let mut column = connection.prepare(&update(COLUMNS))?;
    let mut field = connection.prepare(&update(FIELDS))?;
    for ((_, before), (_, after)) in before.columns().zip(after.columns()) {
        if before.options != after.options {
            column.execute((&after.options, after.id))?;
        }
        for (before, after) in before.pages.iter().zip(&after.pages) {
            if before.options != after.options {
                field.execute((&after.options, after.id))?;
            }
        }
    }
    Ok(())
}

fn update(table: &str) -> String {
    format!("UPDATE {table} SET {OPTIONS} = ?1 WHERE id = ?2")
}

#[cfg(test)]
mod tests {
    use rusqlite::ErrorCode;

    use super::*;

    #[test]
    fn sqlite_refuses_to_write_anything_else() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("studio.grist");
        fs::copy("tests/fixtures/studio.grist", &path).unwrap();
        let connection = open_for_choices(&path).unwrap();
        for sql in [
            "UPDATE Projects SET Title = 'x'",
            "UPDATE _grist_Tables_column SET type = 'Text'",
            "UPDATE _grist_Tables_column SET formula = '', widgetOptions = ''",
            "INSERT INTO _grist_Tables_column (id) VALUES (999)",
            "REPLACE INTO _grist_Tables_column (id) VALUES (13)",
            "DELETE FROM _grist_Views_section_field",
            "DROP TABLE Tasks",
            "ALTER TABLE Tasks ADD COLUMN more",
            "CREATE TABLE more (id)",
            "CREATE TRIGGER more AFTER UPDATE ON Tasks BEGIN DELETE FROM Tasks; END",
            "ATTACH ':memory:' AS more",
            "PRAGMA user_version = 1",
            "VACUUM",
        ] {
            let error = connection.execute(sql, []).unwrap_err();
            let code = error.sqlite_error_code();
            assert_eq!(
                code,
                Some(ErrorCode::AuthorizationForStatementDenied),
                "{sql}"
            );
        }
        assert_eq!(connection.execute(&update(COLUMNS), ("{}", 13)), Ok(1));
        assert_eq!(connection.execute(&update(FIELDS), ("{}", 26)), Ok(1));
    }
}
