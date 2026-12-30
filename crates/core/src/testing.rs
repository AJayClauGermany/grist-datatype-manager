//! Makes documents for the tests of this crate.

use crate::{
    document::{Column, ColumnName, Document, Formula, Role, Runs, Table},
    tally::{Cell, Tally},
};

/// Reads a name such as "Projects.Status".
pub(crate) fn name(name: &str) -> ColumnName {
    let (table, column) = name.split_once('.').expect("a table and a column");
    ColumnName {
        table: table.to_owned(),
        column: column.to_owned(),
    }
}

/// A column that contains these texts.
pub(crate) fn column(name: &str, kind: &str, texts: &[&str]) -> Column {
    let mut tally = Tally::new(kind.into());
    for text in texts {
        tally.add(Cell::Text(text));
    }
    Column {
        id: 0,
        name: name.to_owned(),
        label: name.replace('_', " "),
        role: Role::Content,
        kind: kind.into(),
        formula: None,
        options: String::new(),
        pages: Vec::new(),
        copies: None,
        cells: tally.finish(),
    }
}

/// A column that offers these choices.
pub(crate) fn choices(name: &str, choices: &[&str], texts: &[&str]) -> Column {
    Column {
        options: serde_json::json!({ "choices": choices }).to_string(),
        ..column(name, "Choice", texts)
    }
}

/// A column that a formula calculates.
pub(crate) fn formula(name: &str, code: &str) -> Column {
    Column {
        formula: Some(Formula {
            code: code.to_owned(),
            runs: Runs::Always,
        }),
        ..column(name, "Any", &[])
    }
}

/// A document with these tables, without rows.
pub(crate) fn document(tables: Vec<(&str, Vec<Column>)>) -> Document {
    Document {
        name: "studio".to_owned(),
        tables: tables
            .into_iter()
            .map(|(name, columns)| Table {
                name: name.to_owned(),
                title: name.replace('_', " "),
                rows: 0,
                summarizes: None,
                columns,
            })
            .collect(),
    }
}
