//! Puts together what someone should know about a document.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

use crate::{
    change::{Change, ChangeError},
    document::{Column, ColumnName, Document, Kind, Pattern, Role, Runs, Table, Text},
    formula::{Analysis, Fault, Reach, Slow, analyze, whole, with_room},
    options::{Colors, Options},
};

/// From here on, a formula is moderate, in milliseconds.
const MODERATE: f64 = 100.0;
/// From here on, a formula is heavy, in milliseconds.
const HEAVY: f64 = 1000.0;

/// What someone should know about a document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Review {
    /// Every table.
    pub tables: Vec<TableReview>,
    /// How tables depend on each other. Summary tables only depend on the table that they sum up.
    pub links: Vec<Link>,
    /// Every column with choices, except for copies in summary tables, which follow the original.
    pub choices: Vec<ChoicesReview>,
    /// Every formula, with the heaviest first.
    pub formulas: Vec<FormulaReview>,
}

/// A table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct TableReview {
    /// What formulas call it.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// How many rows it has.
    pub rows: u32,
    /// The table that it sums up, if it is a summary table.
    pub summarizes: Option<String>,
    /// Its columns.
    pub columns: Vec<ColumnReview>,
}

/// A column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct ColumnReview {
    /// What formulas call it.
    pub name: String,
    /// What people call it.
    pub label: String,
    /// Which values belong in it.
    pub kind: Kind,
    /// When its formula runs, if it has one.
    pub runs: Option<Runs>,
    /// Cells without a value.
    pub empty: u32,
    /// Cells whose formula failed.
    pub errors: u32,
    /// Cells with a value that does not belong there.
    pub misfits: u32,
    /// Texts that match no row of the table that it refers to.
    pub strays: Vec<Text>,
    /// What all texts have in common, if another type would fit better.
    pub suggestion: Option<Pattern>,
    /// The formulas that read it.
    pub read_by: Vec<ColumnName>,
}

/// One table depends on another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Link {
    /// The table that depends.
    pub from: String,
    /// The table that it depends on.
    pub to: String,
    /// Columns that refer to its rows.
    pub references: Vec<String>,
    /// Columns whose formula reads it.
    pub formulas: Vec<String>,
}

/// The choices of a column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct ChoicesReview {
    /// The column.
    pub column: ColumnName,
    /// What people call it.
    pub label: String,
    /// What it offers, in its order.
    pub choices: Vec<ChoiceReview>,
    /// What rows have, but it does not offer. The most frequent ones come first.
    pub missing: Vec<Missing>,
    /// Whether Grist wrote something that this app cannot read, and so does not change.
    pub is_unreadable: bool,
}

/// A choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct ChoiceReview {
    /// The choice.
    pub choice: String,
    /// Its colours.
    pub colors: Colors,
    /// How many rows have it.
    pub rows: u32,
    /// The formulas that contain it as text. They could depend on it.
    pub mentions: Vec<ColumnName>,
}

/// A value that is not a choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Missing {
    /// The value.
    pub text: String,
    /// How many rows have it.
    pub rows: u32,
    /// Pages with choices of their own that miss it, if the column offers it. Otherwise empty.
    pub pages: Vec<String>,
}

/// A formula.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct FormulaReview {
    /// The column that it calculates.
    pub column: ColumnName,
    /// What people call it.
    pub label: String,
    /// The formula.
    pub code: String,
    /// When it runs.
    pub runs: Runs,
    /// About how long it takes for all rows, or for a new one if it runs on a trigger.
    pub milliseconds: u32,
    /// The same as a word.
    pub weight: Weight,
    /// In how many rows it failed when Grist calculated it last.
    pub errors: u32,
    /// The columns that it reads.
    pub reads: Vec<Read>,
    /// Why it cannot work.
    pub faults: Vec<Fault>,
    /// What takes time in it.
    pub slow: Vec<Slow>,
}

/// How much time a formula takes for all rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Weight {
    /// Less than 0.1 seconds.
    Light,
    /// Less than a second.
    Moderate,
    /// A second or more.
    Heavy,
}

/// A column that a formula reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Read {
    /// The column.
    pub column: ColumnName,
    /// How it gets there.
    pub reach: Reach,
}

/// Reviews a document as it will be after these changes.
///
/// # Errors
///
/// Fails if a change does not fit the document.
#[tracing::instrument(skip_all)]
pub fn review(document: &Document, changes: &[Change]) -> Result<Review, ChangeError> {
    Ok(review_result(&document.apply(changes)?))
}

fn review_result(document: &Document) -> Review {
    let analyses = with_room(|| analyses(document));
    let mut read_by = HashMap::<_, Vec<_>>::new();
    let mut mentions = HashMap::<_, Vec<_>>::new();
    for (name, analysis) in &analyses {
        for column in analysis.reads.keys() {
            read_by.entry(column).or_default().push(name.clone());
        }
        for text in &analysis.texts {
            mentions
                .entry(text.as_str())
                .or_default()
                .push(name.clone());
        }
    }
    Review {
        tables: document
            .tables
            .iter()
            .map(|table| TableReview {
                name: table.name.clone(),
                title: table.title.clone(),
                rows: table.rows,
                summarizes: table.summarizes.clone(),
                columns: table
                    .columns
                    .iter()
                    .filter(|column| column.role == Role::Content)
                    .map(|column| {
                        let readers = read_by.get(&table.name_of(column));
                        review_column(column, readers.cloned().unwrap_or_default())
                    })
                    .collect(),
            })
            .collect(),
        links: links(document, &analyses),
        choices: document
            .columns()
            .filter(|(_, column)| column.kind.has_choices() && column.copies.is_none())
            .map(|(table, column)| review_choices(table.name_of(column), column, &mentions))
            .collect(),
        formulas: review_formulas(document, &analyses),
    }
}

fn analyses(document: &Document) -> BTreeMap<ColumnName, Analysis> {
    document
        .columns()
        .filter(|(table, column)| !is_part_of_summary(table, column))
        .filter_map(|(table, column)| {
            let formula = column.formula.as_ref()?;
            let analysis = analyze(document, table, &column.name, &formula.code);
            Some((table.name_of(column), analysis))
        })
        .collect()
}

/// Whether Grist adds this column to every summary table. Nobody can change its formula.
fn is_part_of_summary(table: &Table, column: &Column) -> bool {
    table.summarizes.is_some() && matches!(column.name.as_str(), "group" | "count")
}

fn review_column(column: &Column, read_by: Vec<ColumnName>) -> ColumnReview {
    let cells = &column.cells;
    ColumnReview {
        name: column.name.clone(),
        label: column.label.clone(),
        kind: column.kind.clone(),
        runs: column.formula.as_ref().map(|formula| formula.runs),
        empty: cells.empty,
        errors: cells.errors,
        misfits: cells.misfits,
        strays: if column.kind.refers_to().is_some() {
            most_frequent(cells.texts.clone(), |text| text.rows)
        } else {
            Vec::new()
        },
        suggestion: cells.pattern.filter(|_| column.formula.is_none()),
        read_by,
    }
}

/// Keeps the order of those that are as frequent.
fn most_frequent<T>(mut texts: Vec<T>, rows: impl Fn(&T) -> u32) -> Vec<T> {
    texts.sort_by_key(|text| std::cmp::Reverse(rows(text)));
    texts
}

fn review_choices(
    name: ColumnName,
    column: &Column,
    mentions: &HashMap<&str, Vec<ColumnName>>,
) -> ChoicesReview {
    let pages: Result<Vec<_>, _> = column
        .pages
        .iter()
        .map(|page| {
            page.options
                .parse()
                .map(|options: Options| (&page.title, options))
        })
        .collect();
    let (Ok(options), Ok(pages)) = (column.options.parse::<Options>(), pages) else {
        return ChoicesReview {
            column: name,
            label: column.label.clone(),
            choices: Vec::new(),
            missing: Vec::new(),
            is_unreadable: true,
        };
    };
    let rows: HashMap<_, _> = column
        .cells
        .texts
        .iter()
        .map(|text| (text.text.as_str(), text.rows))
        .collect();
    let missing = column
        .cells
        .texts
        .iter()
        .filter_map(|Text { text, rows }| {
            let pages: Vec<_> = if options.offers(text) {
                let pages = pages.iter().filter(|(_, options)| !options.offers(text));
                pages.map(|(title, _)| (*title).clone()).collect()
            } else {
                Vec::new()
            };
            (!options.offers(text) || !pages.is_empty()).then(|| Missing {
                text: text.clone(),
                rows: *rows,
                pages,
            })
        })
        .collect();
    ChoicesReview {
        column: name,
        label: column.label.clone(),
        choices: options
            .choices()
            .map(|choice| ChoiceReview {
                choice: choice.to_owned(),
                colors: options.colors(choice),
                rows: rows.get(choice).copied().unwrap_or_default(),
                mentions: mentions.get(choice).cloned().unwrap_or_default(),
            })
            .collect(),
        missing: most_frequent(missing, |missing| missing.rows),
        is_unreadable: false,
    }
}

fn review_formulas(
    document: &Document,
    analyses: &BTreeMap<ColumnName, Analysis>,
) -> Vec<FormulaReview> {
    let mut formulas: Vec<_> = document
        .columns()
        .filter_map(|(table, column)| {
            let name = table.name_of(column);
            let found = analyses.get(&name)?;
            let formula = column.formula.as_ref()?;
            let rows = match formula.runs {
                Runs::Always => f64::from(table.rows),
                Runs::OnTrigger => 1.0,
            };
            let time = found.time * rows / 1000.0;
            let circular = circle(document, analyses, &name);
            let review = FormulaReview {
                label: column.label.clone(),
                code: formula.code.clone(),
                runs: formula.runs,
                milliseconds: whole(time),
                weight: if time >= HEAVY {
                    Weight::Heavy
                } else if time >= MODERATE {
                    Weight::Moderate
                } else {
                    Weight::Light
                },
                errors: column.cells.errors,
                reads: found
                    .reads
                    .iter()
                    .map(|(column, (reach, _))| Read {
                        column: column.clone(),
                        reach: *reach,
                    })
                    .collect(),
                faults: found.faults.iter().cloned().chain(circular).collect(),
                slow: found.slow.iter().cloned().collect(),
                column: name,
            };
            Some((time, review))
        })
        .collect();
    formulas.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    formulas.into_iter().map(|(_, review)| review).collect()
}

/// Finds the shortest way on which a formula needs its own result, in the same row.
fn circle(
    document: &Document,
    analyses: &BTreeMap<ColumnName, Analysis>,
    start: &ColumnName,
) -> Option<Fault> {
    let reads = |name: &ColumnName| {
        // A formula that runs on a trigger reads what is there, without calculating it.
        let is_calculated = document
            .column(name)
            .and_then(|column| column.formula.as_ref())
            .is_some_and(|formula| formula.runs == Runs::Always);
        analyses
            .get(name)
            .filter(|_| is_calculated)
            .into_iter()
            .flat_map(|analysis| &analysis.reads)
            .filter(|(_, (reach, _))| *reach == Reach::Row)
            .map(|(column, _)| column)
    };
    let mut seen = HashSet::new();
    let mut paths = VecDeque::from([vec![start]]);
    while let Some(path) = paths.pop_front() {
        let last = path.last()?;
        for next in reads(last) {
            let path: Vec<_> = path.iter().copied().chain([next]).collect();
            if next == start {
                return Some(Fault::Circular {
                    through: path.into_iter().skip(1).cloned().collect(),
                });
            }
            if seen.insert(next) {
                paths.push_back(path);
            }
        }
    }
    None
}

fn links(document: &Document, analyses: &BTreeMap<ColumnName, Analysis>) -> Vec<Link> {
    let mut links = BTreeMap::<(&str, &str), Link>::new();
    let is_ordinary = |name: &str| {
        document
            .table(name)
            .is_some_and(|table| table.summarizes.is_none())
    };
    for (table, column) in document.columns() {
        let name = table.name_of(column);
        let referred = column.kind.refers_to().map(|to| (to, false));
        let read = analyses.get(&name).into_iter();
        let read = read
            .flat_map(|analysis| analysis.reads.keys())
            .map(|column| (column.table.as_str(), true));
        for (to, is_formula) in referred.into_iter().chain(read) {
            if (to == table.name && is_formula) || !is_ordinary(&table.name) || !is_ordinary(to) {
                continue;
            }
            let link = links.entry((&table.name, to)).or_insert_with(|| Link {
                from: table.name.clone(),
                to: to.to_owned(),
                references: Vec::new(),
                formulas: Vec::new(),
            });
            let columns = if is_formula {
                &mut link.formulas
            } else {
                &mut link.references
            };
            if !columns.contains(&column.name) {
                columns.push(column.name.clone());
            }
        }
    }
    links.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document::{Formula, Page},
        testing::{choices, column, document, formula, name},
    };

    fn reviewed(tables: Vec<(&str, Vec<Column>)>) -> Review {
        review_result(&document(tables))
    }

    #[test]
    fn lists_values_that_are_not_a_choice() {
        let mut contributors = choices(
            "Contributors",
            &["Ada", "Grace", "Linus"],
            &[
                r#"["Grace","Dennis"]"#,
                r#"["Margaret"]"#,
                r#"["Margaret"]"#,
            ],
        );
        contributors.kind = Kind::ChoiceList;
        contributors.cells = column(
            "",
            "ChoiceList",
            &[
                r#"["Grace","Dennis"]"#,
                r#"["Margaret"]"#,
                r#"["Margaret"]"#,
            ],
        )
        .cells;
        let review = reviewed(vec![("Projects", vec![contributors])]);
        let [found] = review.choices.as_slice() else {
            panic!("one column has choices");
        };
        let missing = |text: &str, rows| Missing {
            text: text.to_owned(),
            rows,
            pages: Vec::new(),
        };
        assert_eq!(
            found.missing,
            [missing("Margaret", 2), missing("Dennis", 1)]
        );
        let used: Vec<_> = found
            .choices
            .iter()
            .map(|choice| (choice.choice.as_str(), choice.rows))
            .collect();
        assert_eq!(used, [("Ada", 0), ("Grace", 1), ("Linus", 0)]);
    }

    #[test]
    fn names_the_page_that_misses_a_choice() {
        let mut status = choices("Status", &["Active", "Archived"], &["Active", "Archived"]);
        status.pages = vec![Page {
            id: 1,
            title: "Board".to_owned(),
            options: r#"{"choices":["Active"]}"#.to_owned(),
        }];
        let review = reviewed(vec![("Projects", vec![status])]);
        assert_eq!(
            review.choices[0].missing,
            [Missing {
                text: "Archived".to_owned(),
                rows: 1,
                pages: vec!["Board".to_owned()],
            }]
        );
    }

    #[test]
    fn names_the_formula_that_mentions_a_choice() {
        let status = choices("Status", &["Active", "Archived"], &["Active"]);
        let late = formula("Late", r#"$Status != "Archived""#);
        let review = reviewed(vec![("Projects", vec![status, late])]);
        let [active, archived] = review.choices[0].choices.as_slice() else {
            panic!("there are two choices");
        };
        assert_eq!((active.rows, active.mentions.len()), (1, 0));
        assert_eq!(archived.mentions, [name("Projects.Late")]);
    }

    #[test]
    fn leaves_choices_alone_that_it_cannot_read() {
        let mut status = choices("Status", &[], &["Active"]);
        status.options = r#"{"choices":"Active"}"#.to_owned();
        let review = reviewed(vec![("Projects", vec![status])]);
        assert!(review.choices[0].is_unreadable);
        assert_eq!(review.choices[0].missing, []);
    }

    #[test]
    fn shows_how_tables_fit_together() {
        let hours = formula("Hours", "SUM(Tasks.lookupRecords(Assignee=$Name).Hours)");
        let review = reviewed(vec![
            ("People", vec![column("Name", "Text", &[]), hours]),
            ("Projects", vec![column("Parent", "Ref:Projects", &[])]),
            (
                "Tasks",
                vec![
                    column("Project", "Ref:Projects", &[]),
                    column("Assignee", "Text", &[]),
                    column("Hours", "Numeric", &[]),
                ],
            ),
        ]);
        let link = |from: &str, to: &str, references: &[&str], formulas: &[&str]| Link {
            from: from.to_owned(),
            to: to.to_owned(),
            references: references.iter().copied().map(str::to_owned).collect(),
            formulas: formulas.iter().copied().map(str::to_owned).collect(),
        };
        assert_eq!(
            review.links,
            [
                link("People", "Tasks", &[], &["Hours"]),
                link("Projects", "Projects", &["Parent"], &[]),
                link("Tasks", "Projects", &["Project"], &[]),
            ]
        );
        assert_eq!(review.tables[2].columns[2].read_by, [name("People.Hours")]);
    }

    #[test]
    fn finds_formulas_that_need_their_own_result() {
        let through = |review: &Review| -> BTreeMap<String, Vec<String>> {
            let formulas = review.formulas.iter();
            formulas
                .flat_map(|formula| formula.faults.iter().map(move |fault| (formula, fault)))
                .map(|(formula, fault)| {
                    let Fault::Circular { through } = fault else {
                        panic!("{fault:?} is something else");
                    };
                    let through = through.iter().map(|name| name.column.clone());
                    (formula.column.column.clone(), through.collect())
                })
                .collect()
        };
        let columns = vec![
            formula("Own", "$Own + 1"),
            formula("One", "$Two"),
            formula("Two", "$Three"),
            formula("Three", "$One"),
            formula("Outside", "$One"),
        ];
        let found = through(&reviewed(vec![("Tasks", columns)]));
        assert_eq!(found["Own"], ["Own"]);
        assert_eq!(found["One"], ["Two", "Three", "One"]);
        assert!(!found.contains_key("Outside"));

        // Adds to what is there, whenever something else changes.
        let mut counter = formula("Counter", "$Counter + 1");
        counter.formula = Some(Formula {
            code: "$Counter + 1".to_owned(),
            runs: Runs::OnTrigger,
        });
        assert!(through(&reviewed(vec![("Tasks", vec![counter])])).is_empty());
    }

    #[test]
    fn lists_the_heaviest_formula_first() {
        let mut document = document(vec![
            (
                "Projects",
                vec![
                    formula("Light", "$id * 2"),
                    formula(
                        "Heavy",
                        "sum(t.Hours for t in Tasks.all if t.Project == rec)",
                    ),
                ],
            ),
            (
                "Tasks",
                vec![
                    column("Project", "Ref:Projects", &[]),
                    column("Hours", "Numeric", &[]),
                ],
            ),
        ]);
        document.tables[0].rows = 1000;
        document.tables[1].rows = 4000;
        let review = review_result(&document);
        let weights: Vec<_> = review
            .formulas
            .iter()
            .map(|formula| (formula.column.column.as_str(), formula.weight))
            .collect();
        assert_eq!(
            weights,
            [("Heavy", Weight::Heavy), ("Light", Weight::Light)]
        );
    }
}
