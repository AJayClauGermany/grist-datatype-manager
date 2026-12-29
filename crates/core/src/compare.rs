//! Compares a document with another one, such as its template.

use serde::{Deserialize, Serialize};

use crate::{
    change::{Change, ChangeError},
    document::{Column, ColumnName, Document, Formula, Kind, Role, Table},
    options::{Colors, Options},
};

/// Two tables with different names that belong together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct TablePair {
    /// The table in the open document.
    pub here: String,
    /// The table in the other one.
    pub there: String,
}

/// How two documents differ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Comparison {
    /// Tables that only the open document has.
    pub only_here: Vec<String>,
    /// Tables that only the other document has.
    pub only_there: Vec<String>,
    /// Tables that both have, if something in them is different.
    pub tables: Vec<TableComparison>,
}

/// How two tables differ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct TableComparison {
    /// Which tables these are.
    pub tables: TablePair,
    /// Columns that only the table in the open document has.
    pub only_here: Vec<String>,
    /// Columns that only the other table has.
    pub only_there: Vec<String>,
    /// Columns that both have, if they are different.
    pub columns: Vec<ColumnComparison>,
}

/// How two columns differ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct ColumnComparison {
    /// The column in the open document.
    pub column: ColumnName,
    /// What is different.
    pub differences: Vec<Difference>,
    /// Takes over choices and colours from the other column. Empty if there is nothing to take.
    pub changes: Vec<Change>,
}

/// Something that is different in a column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Difference {
    /// The type.
    Type {
        /// In the open document.
        here: Kind,
        /// In the other one.
        there: Kind,
    },
    /// The formula, or whether there is one.
    Formula {
        /// In the open document.
        here: Option<Formula>,
        /// In the other one.
        there: Option<Formula>,
    },
    /// What people call it.
    Label {
        /// In the open document.
        here: String,
        /// In the other one.
        there: String,
    },
    /// A choice that only the other one offers.
    MissingChoice {
        /// The choice.
        choice: String,
        /// Its colours there.
        colors: Colors,
    },
    /// A choice that only the open document offers.
    ExtraChoice {
        /// The choice.
        choice: String,
        /// Its colours here.
        colors: Colors,
    },
    /// The colours of a choice.
    Colors {
        /// The choice.
        choice: String,
        /// In the open document.
        here: Colors,
        /// In the other one.
        there: Colors,
    },
}

/// Compares the open document, as it will be after these changes, with another one or with itself.
/// If two tables are given, compares only those.
///
/// # Errors
///
/// Fails if a change does not fit the document.
#[tracing::instrument(skip_all)]
pub fn compare(
    document: &Document,
    changes: &[Change],
    other: Option<&Document>,
    tables: Option<&TablePair>,
) -> Result<Comparison, ChangeError> {
    let here = document.apply(changes)?;
    Ok(compare_results(&here, other.unwrap_or(&here), tables))
}

fn compare_results(here: &Document, there: &Document, tables: Option<&TablePair>) -> Comparison {
    if let Some(pair) = tables {
        return Comparison {
            only_here: Vec::new(),
            only_there: Vec::new(),
            tables: here
                .table(&pair.here)
                .zip(there.table(&pair.there))
                .and_then(|(here, there)| compare_tables(here, there))
                .into_iter()
                .collect(),
        };
    }
    // Summary tables follow from the others.
    let tables = |document: &'_ Document| -> Vec<Table> {
        let tables = document.tables.iter();
        tables
            .filter(|table| table.summarizes.is_none())
            .cloned()
            .collect()
    };
    let (here, there) = (tables(here), tables(there));
    let find = |name: &str| there.iter().find(|table| table.name == name);
    Comparison {
        only_here: missing(here.iter().map(|table| &table.name), |name| {
            find(name).is_some()
        }),
        only_there: missing(there.iter().map(|table| &table.name), |name| {
            here.iter().any(|table| table.name == name)
        }),
        tables: here
            .iter()
            .filter_map(|table| compare_tables(table, find(&table.name)?))
            .collect(),
    }
}

fn missing<'a>(
    names: impl Iterator<Item = &'a String>,
    is_there: impl Fn(&str) -> bool,
) -> Vec<String> {
    names.filter(|name| !is_there(name)).cloned().collect()
}

fn compare_tables(here: &Table, there: &Table) -> Option<TableComparison> {
    let names = |table: &Table| -> Vec<String> {
        let columns = table.columns.iter();
        columns
            .filter(|column| column.role == Role::Content)
            .map(|column| column.name.clone())
            .collect()
    };
    let comparison = TableComparison {
        tables: TablePair {
            here: here.name.clone(),
            there: there.name.clone(),
        },
        only_here: missing(names(here).iter(), |name| there.column(name).is_some()),
        only_there: missing(names(there).iter(), |name| here.column(name).is_some()),
        columns: here
            .columns
            .iter()
            .filter(|column| column.role == Role::Content)
            .filter_map(|column| {
                compare_columns(here.name_of(column), column, there.column(&column.name)?)
            })
            .collect(),
    };
    let is_same = comparison.only_here.is_empty()
        && comparison.only_there.is_empty()
        && comparison.columns.is_empty();
    (!is_same).then_some(comparison)
}

fn compare_columns(name: ColumnName, here: &Column, there: &Column) -> Option<ColumnComparison> {
    let mut differences = Vec::new();
    if here.kind != there.kind {
        differences.push(Difference::Type {
            here: here.kind.clone(),
            there: there.kind.clone(),
        });
    }
    let same = |one: &Formula, other: &Formula| {
        one.runs == other.runs && one.code.trim() == other.code.trim()
    };
    let has_same_formula = match (&here.formula, &there.formula) {
        (Some(one), Some(other)) => same(one, other),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    };
    if !has_same_formula {
        differences.push(Difference::Formula {
            here: here.formula.clone(),
            there: there.formula.clone(),
        });
    }
    if here.label != there.label {
        differences.push(Difference::Label {
            here: here.label.clone(),
            there: there.label.clone(),
        });
    }
    let mut changes = Vec::new();
    if here.kind.has_choices()
        && there.kind.has_choices()
        && let (Ok(here), Ok(there)) = (here.options.parse(), there.options.parse())
    {
        compare_choices(&name, &here, &there, &mut differences, &mut changes);
    }
    (!differences.is_empty()).then_some(ColumnComparison {
        column: name,
        differences,
        changes,
    })
}

fn compare_choices(
    column: &ColumnName,
    here: &Options,
    there: &Options,
    differences: &mut Vec<Difference>,
    changes: &mut Vec<Change>,
) {
    for choice in there.choices() {
        let colors = there.colors(choice);
        let (column, choice) = (column.clone(), choice.to_owned());
        if !here.offers(&choice) {
            differences.push(Difference::MissingChoice {
                choice: choice.clone(),
                colors: colors.clone(),
            });
            changes.push(Change::Add {
                column,
                choice,
                colors,
            });
        } else if here.colors(&choice) != colors {
            differences.push(Difference::Colors {
                here: here.colors(&choice),
                there: colors.clone(),
                choice: choice.clone(),
            });
            changes.push(Change::Paint {
                column,
                choice,
                colors,
            });
        }
    }
    let extra = here.choices().filter(|choice| !there.offers(choice));
    differences.extend(extra.map(|choice| Difference::ExtraChoice {
        choice: choice.to_owned(),
        colors: here.colors(choice),
    }));
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::{choices, column, document, formula, name};

    fn green() -> Colors {
        Colors {
            fill: "#D0F4C5".parse().ok(),
            text: None,
        }
    }

    /// Offers Planned and Done, and Paused only here, or Blocked only there.
    fn status(other: &str, done: &Colors) -> Column {
        let mut status = choices("Status", &["Planned", "Done", other], &[]);
        status.options = json!({
            "choices": ["Planned", "Done", other],
            "choiceOptions": {"Done": {"fillColor": done.fill}},
        })
        .to_string();
        status
    }

    fn difference(here: Column, there: Column) -> Vec<Difference> {
        let here = document(vec![("Projects", vec![here])]);
        let there = document(vec![("Projects", vec![there])]);
        let tables = compare_results(&here, &there, None).tables;
        tables
            .into_iter()
            .flat_map(|table| table.columns)
            .flat_map(|column| column.differences)
            .collect()
    }

    #[test]
    fn takes_over_choices_and_colours() {
        let here = document(vec![(
            "Projects",
            vec![status("Paused", &Colors::default())],
        )]);
        let there = document(vec![("Projects", vec![status("Blocked", &green())])]);

        let comparison = compare_results(&here, &there, None);
        let [found] = comparison.tables[0].columns.as_slice() else {
            panic!("one column is different");
        };
        assert_eq!(
            found.differences,
            [
                Difference::Colors {
                    choice: "Done".to_owned(),
                    here: Colors::default(),
                    there: green(),
                },
                Difference::MissingChoice {
                    choice: "Blocked".to_owned(),
                    colors: Colors::default(),
                },
                Difference::ExtraChoice {
                    choice: "Paused".to_owned(),
                    colors: Colors::default(),
                },
            ]
        );

        let after = here.apply(&found.changes).expect("possible");
        let left = compare_results(&after, &there, None);
        assert_eq!(left.tables[0].columns[0].changes, []);
        assert_eq!(left.tables[0].columns[0].differences.len(), 1);
    }

    #[test]
    fn says_that_a_copy_is_the_same() {
        let document = document(vec![(
            "Projects",
            vec![status("Paused", &green()), formula("Late", "$Due < NOW()")],
        )]);
        let comparison = compare_results(&document, &document.clone(), None);
        assert_eq!(
            comparison,
            Comparison {
                only_here: Vec::new(),
                only_there: Vec::new(),
                tables: Vec::new(),
            }
        );
    }

    #[test]
    fn compares_type_formula_and_label() {
        let mut other = formula("Hours", "$Days * 7");
        other.kind = Kind::Integer;
        "Hours of work".clone_into(&mut other.label);
        let found = difference(formula("Hours", " $Days * 8\n"), other.clone());
        assert!(matches!(
            found.as_slice(),
            [
                Difference::Type { .. },
                Difference::Formula { .. },
                Difference::Label { .. }
            ]
        ));
        assert_eq!(difference(other.clone(), other), []);
    }

    #[test]
    fn compares_two_tables_of_one_document() {
        let title = || column("Title", "Text", &[]);
        let document = document(vec![
            ("Tasks", vec![title(), column("Day", "Date", &[])]),
            ("Tasks_2025", vec![title()]),
        ]);
        let tables = TablePair {
            here: "Tasks".to_owned(),
            there: "Tasks_2025".to_owned(),
        };
        let comparison = compare_results(&document, &document, Some(&tables));
        assert_eq!(comparison.tables[0].only_here, ["Day"]);
        assert_eq!(comparison.tables[0].columns, []);
        assert_eq!(name("Tasks.Day").to_string(), "Tasks.Day");
    }

    #[test]
    fn lists_tables_that_only_one_has() {
        let here = document(vec![("Projects", vec![]), ("Tasks", vec![])]);
        let there = document(vec![("Tasks", vec![]), ("People", vec![])]);
        let comparison = compare_results(&here, &there, None);
        assert_eq!(comparison.only_here, ["Projects"]);
        assert_eq!(comparison.only_there, ["People"]);
    }
}
