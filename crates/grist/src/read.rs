//! Reads what a document consists of. Grist describes it in tables that start with `_grist_`.

use std::{collections::HashMap, iter, path::Path, time::Duration};

use app_core::{
    Cell, Cells, Column, ColumnName, Document, Formula, Kind, Page, Role, Runs, Table, Tally,
};
use rusqlite::{Connection, ErrorCode, OpenFlags, Row, config::DbConfig, types::ValueRef};
use serde::{Deserialize, Serialize};

/// The first version that has every list which is read here.
const OLDEST_VERSION: u32 = 32;
/// Grist's own columns start with this.
const HELPER: &str = "gristHelper_";
/// Tables that only exist while someone imports a file.
const IMPORT: &str = "GristHidden_";

/// Why a document cannot be opened.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "_tag")]
pub enum OpenError {
    /// There is no such file.
    #[error("the file is gone")]
    Missing,
    /// It is something else.
    #[error("this is not a Grist document")]
    NotGrist,
    /// Grist changes older documents when it opens them.
    #[error("the document is from an older version of Grist; open it there once")]
    TooOld,
    /// The file cannot be read, or its structure is unknown.
    #[error("the document cannot be read: {message}")]
    Unreadable {
        /// What went wrong.
        message: String,
    },
}

impl From<rusqlite::Error> for OpenError {
    fn from(error: rusqlite::Error) -> Self {
        tracing::warn!(?error, "reading a document failed");
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase) => Self::NotGrist,
            _ => Self::Unreadable {
                message: error.to_string(),
            },
        }
    }
}

/// Reads a document, without its rows.
///
/// # Errors
///
/// Fails if the file is not a document that this app knows.
#[tracing::instrument(skip_all)]
pub fn read(path: &Path) -> Result<Document, OpenError> {
    read_from(&open(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?, path)
}

pub(crate) fn open(path: &Path, access: OpenFlags) -> Result<Connection, OpenError> {
    if !path.is_file() {
        return Err(OpenError::Missing);
    }
    let connection = Connection::open_with_flags(path, access | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    connection.busy_timeout(Duration::from_secs(2))?;
    // Someone else made this file, so nothing in it may run.
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    Ok(connection)
}

/// A row of `_grist_Tables`.
struct TableRow {
    id: u32,
    name: String,
    title: String,
    summarizes: u32,
}

/// A row of `_grist_Tables_column`.
struct ColumnRow {
    id: u32,
    name: String,
    label: String,
    kind: Kind,
    formula: Option<Formula>,
    options: String,
    copies: u32,
}

pub(crate) fn read_from(connection: &Connection, path: &Path) -> Result<Document, OpenError> {
    check_version(connection)?;
    let table_rows = table_rows(connection)?;
    let mut column_rows = column_rows(connection)?;
    let table_names: HashMap<_, _> = table_rows
        .iter()
        .map(|table| (table.id, table.name.clone()))
        .collect();
    let column_names = column_names(&table_names, &column_rows);
    let mut pages = pages(connection)?;
    let styled = styled(connection)?;

    let mut tables = Vec::new();
    for table in table_rows {
        if table.name.starts_with(IMPORT) {
            continue;
        }
        let columns: Vec<_> = column_rows
            .remove(&table.id)
            .into_iter()
            .flatten()
            .filter_map(|column| Some((role(&column.name)?, column)))
            .collect();
        let (rows, cells) = count(connection, &table.name, &columns)?;
        let columns = columns
            .into_iter()
            .zip(cells)
            .map(|((role, column), cells)| Column {
                id: column.id,
                label: styled.get(&column.id).cloned().unwrap_or(column.label),
                name: column.name,
                role,
                kind: column.kind,
                formula: column.formula,
                options: column.options,
                pages: pages.remove(&column.id).unwrap_or_default(),
                copies: column_names.get(&column.copies).cloned(),
                cells,
            })
            .collect();
        tables.push(Table {
            title: table.title,
            name: table.name,
            rows,
            summarizes: table_names.get(&table.summarizes).cloned(),
            columns,
        });
    }
    let name = path.file_stem().unwrap_or_default();
    Ok(Document {
        name: name.to_string_lossy().into_owned(),
        tables,
    })
}

fn table_rows(connection: &Connection) -> Result<Vec<TableRow>, OpenError> {
    query(
        connection,
        "SELECT t.id, t.tableId, coalesce(nullif(s.title, ''), t.tableId), t.summarySourceTable
         FROM _grist_Tables t LEFT JOIN _grist_Views_section s ON s.id = t.rawViewSectionRef
         WHERE t.tableId <> '' ORDER BY t.id",
        |row| {
            Ok(TableRow {
                id: row.get(0)?,
                name: row.get(1)?,
                title: row.get(2)?,
                summarizes: row.get(3)?,
            })
        },
    )
}

/// The columns of each table.
fn column_rows(connection: &Connection) -> Result<HashMap<u32, Vec<ColumnRow>>, OpenError> {
    by_parent(
        connection,
        "SELECT parentId, id, colId, label, type, isFormula, formula, widgetOptions,
                summarySourceCol
         FROM _grist_Tables_column WHERE colId <> '' ORDER BY parentPos, id",
        |row| {
            let code: String = row.get("formula")?;
            let runs = if row.get("isFormula")? {
                Runs::Always
            } else {
                Runs::OnTrigger
            };
            Ok(ColumnRow {
                id: row.get("id")?,
                name: row.get("colId")?,
                label: row.get("label")?,
                kind: Kind::from(row.get::<_, String>("type")?.as_str()),
                formula: (!code.trim().is_empty()).then_some(Formula { code, runs }),
                options: row.get("widgetOptions")?,
                copies: row.get("summarySourceCol")?,
            })
        },
    )
}

fn column_names(
    tables: &HashMap<u32, String>,
    columns: &HashMap<u32, Vec<ColumnRow>>,
) -> HashMap<u32, ColumnName> {
    let mut names = HashMap::new();
    for (table, columns) in columns {
        let Some(table) = tables.get(table) else {
            continue;
        };
        names.extend(columns.iter().map(|column| {
            let name = ColumnName {
                table: table.clone(),
                column: column.name.clone(),
            };
            (column.id, name)
        }));
    }
    names
}

/// The pages with settings of their own for each column.
fn pages(connection: &Connection) -> Result<HashMap<u32, Vec<Page>>, OpenError> {
    by_parent(
        connection,
        "SELECT f.colRef, f.id, coalesce(v.name, 'Raw data'), f.widgetOptions
         FROM _grist_Views_section_field f
         JOIN _grist_Views_section s ON s.id = f.parentId
         LEFT JOIN _grist_Views v ON v.id = s.parentId
         WHERE f.widgetOptions <> '' ORDER BY f.id",
        |row| {
            Ok(Page {
                id: row.get(1)?,
                title: row.get(2)?,
                options: row.get(3)?,
            })
        },
    )
}

fn check_version(connection: &Connection) -> Result<(), OpenError> {
    let is_document = connection
        .prepare("SELECT 1 FROM sqlite_schema WHERE name = '_grist_DocInfo'")?
        .exists([])?;
    if !is_document {
        return Err(OpenError::NotGrist);
    }
    let version: u32 = connection.query_row(
        "SELECT schemaVersion FROM _grist_DocInfo WHERE id = 1",
        [],
        |row| row.get(0),
    )?;
    if version < OLDEST_VERSION {
        return Err(OpenError::TooOld);
    }
    Ok(())
}

/// What a column is there for. None if nobody needs to know about it.
fn role(name: &str) -> Option<Role> {
    if name.starts_with(HELPER) {
        name.contains("ConditionalRule").then_some(Role::Style)
    } else {
        (name != "manualSort").then_some(Role::Content)
    }
}

/// Which column each conditional style belongs to, by the id of its formula.
fn styled(connection: &Connection) -> Result<HashMap<u32, String>, OpenError> {
    let rules: Vec<(String, String)> = query(
        connection,
        "SELECT rules, 'Style of ' || label FROM _grist_Tables_column WHERE rules <> ''
         UNION ALL
         SELECT f.rules, 'Style of ' || c.label FROM _grist_Views_section_field f
         JOIN _grist_Tables_column c ON c.id = f.colRef WHERE f.rules <> ''
         UNION ALL
         SELECT rules, 'Style of rows' FROM _grist_Views_section WHERE rules <> ''",
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(rules
        .into_iter()
        .flat_map(|(ids, label)| {
            let ids: Vec<u32> = serde_json::from_str(&ids).unwrap_or_default();
            ids.into_iter().map(move |id| (id, label.clone()))
        })
        .collect())
}

fn query<T>(
    connection: &Connection,
    sql: &str,
    read: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, OpenError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], read)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Groups rows by their first column.
fn by_parent<T>(
    connection: &Connection,
    sql: &str,
    mut read: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<HashMap<u32, Vec<T>>, OpenError> {
    let rows = query(connection, sql, |row| Ok((row.get(0)?, read(row)?)))?;
    let mut parents = HashMap::<_, Vec<_>>::new();
    for (parent, row) in rows {
        parents.entry(parent).or_default().push(row);
    }
    Ok(parents)
}

/// Counts the rows of a table, and what is in the cells of these columns.
fn count(
    connection: &Connection,
    table: &str,
    columns: &[(Role, ColumnRow)],
) -> Result<(u32, Vec<Cells>), OpenError> {
    let quote = |name: &str| format!("\"{}\"", name.replace('"', "\"\""));
    // SQLite takes an unknown name for a text, unless it says which table it is in.
    let names = columns.iter().map(|(_, column)| quote(&column.name));
    let names: Vec<_> = iter::once("id".to_owned()).chain(names).collect();
    let mut statement = connection.prepare(&format!(
        "SELECT t.{} FROM {} t",
        names.join(", t."),
        quote(table)
    ))?;
    let mut tallies: Vec<_> = columns
        .iter()
        .map(|(_, column)| Tally::new(column.kind.clone()))
        .collect();
    let mut count: u32 = 0;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        count = count.saturating_add(1);
        for (index, tally) in (1_usize..).zip(&mut tallies) {
            match row.get_ref(index)? {
                ValueRef::Null => tally.add(Cell::Null),
                ValueRef::Integer(value) => tally.add(Cell::Integer(value)),
                ValueRef::Real(value) => tally.add(Cell::Real(value)),
                ValueRef::Text(value) => tally.add(Cell::Text(&String::from_utf8_lossy(value))),
                ValueRef::Blob(value) => tally.add(Cell::Blob(value)),
            }
        }
    }
    Ok((count, tallies.into_iter().map(Tally::finish).collect()))
}
