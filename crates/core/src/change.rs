//! Changes to choices, the only thing that this app changes in a document.

use std::iter;

use serde::{Deserialize, Serialize};

use crate::{
    document::{Column, ColumnName, Document},
    options::{Colors, Options, Unreadable},
};

/// Something that a person approved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Change {
    /// Offers another choice, as the last one.
    Add {
        /// The column that offers it.
        column: ColumnName,
        /// The choice.
        choice: String,
        /// Its colours.
        colors: Colors,
    },
    /// Stops to offer a choice.
    Remove {
        /// The column that offers it.
        column: ColumnName,
        /// The choice.
        choice: String,
    },
    /// Shows a choice in other colours.
    Paint {
        /// The column that offers it.
        column: ColumnName,
        /// The choice.
        choice: String,
        /// Its new colours.
        colors: Colors,
    },
}

/// Why a change is not possible.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum ChangeError {
    /// The column is gone.
    #[error("there is no column {column}")]
    NoColumn {
        /// The column.
        column: ColumnName,
    },
    /// The column has another type.
    #[error("{column} is not a column with choices")]
    NoChoices {
        /// The column.
        column: ColumnName,
    },
    /// The choice is not offered, so it has no colours.
    #[error("{column} does not offer {choice:?}")]
    NotOffered {
        /// The column.
        column: ColumnName,
        /// The choice.
        choice: String,
    },
    /// Rows would be left with a value that is not a choice.
    #[error("{choice:?} is still in use in {column}, in {rows} rows")]
    InUse {
        /// The column.
        column: ColumnName,
        /// The choice.
        choice: String,
        /// How many rows have it.
        rows: u32,
    },
    /// Grist wrote something that this app does not know, and could destroy.
    #[error("the choices of {column} cannot be read")]
    Unreadable {
        /// The column.
        column: ColumnName,
    },
}

impl Change {
    /// The column and choice that it is about.
    #[must_use]
    pub const fn subject(&self) -> (&ColumnName, &String) {
        match self {
            Self::Add { column, choice, .. }
            | Self::Remove { column, choice }
            | Self::Paint { column, choice, .. } => (column, choice),
        }
    }
}

/// Adds a change to a list, so that the list has one for each choice.
#[must_use]
pub fn amend(changes: Vec<Change>, change: Change) -> Vec<Change> {
    let earlier = changes
        .iter()
        .find(|earlier| earlier.subject() == change.subject());
    let change = match (earlier, change) {
        // It has to be added still, but in other colours.
        (
            Some(Change::Add { .. }),
            Change::Paint {
                column,
                choice,
                colors,
            },
        ) => Change::Add {
            column,
            choice,
            colors,
        },
        (_, change) => change,
    };
    let mut changes = changes;
    match changes
        .iter_mut()
        .find(|earlier| earlier.subject() == change.subject())
    {
        Some(earlier) => *earlier = change,
        None => changes.push(change),
    }
    changes
}

impl Document {
    /// Says what the document looks like after all changes. If one is not possible, none is made.
    ///
    /// # Errors
    ///
    /// Fails if a change does not fit the document.
    pub fn apply(&self, changes: &[Change]) -> Result<Self, ChangeError> {
        let mut document = self.clone();
        for change in changes {
            document.apply_one(change)?;
        }
        Ok(document)
    }

    fn apply_one(&mut self, change: &Change) -> Result<(), ChangeError> {
        let (name, choice) = change.subject();
        let unreadable = || ChangeError::Unreadable {
            column: name.clone(),
        };
        let column = self.column(name).ok_or_else(|| ChangeError::NoColumn {
            column: name.clone(),
        })?;
        if !column.kind.has_choices() {
            return Err(ChangeError::NoChoices {
                column: name.clone(),
            });
        }
        let before: Options = column.options.parse().map_err(|Unreadable| unreadable())?;
        match change {
            Change::Add { .. } => {}
            Change::Remove { .. } => {
                if let Some(used) = column.cells.texts.iter().find(|used| used.text == *choice) {
                    return Err(ChangeError::InUse {
                        column: name.clone(),
                        choice: choice.clone(),
                        rows: used.rows,
                    });
                }
            }
            Change::Paint { .. } => {
                if !before.offers(choice) {
                    return Err(ChangeError::NotOffered {
                        column: name.clone(),
                        choice: choice.clone(),
                    });
                }
            }
        }

        let copies = self
            .tables
            .iter_mut()
            .flat_map(|table| {
                let table_name = table.name.clone();
                table
                    .columns
                    .iter_mut()
                    .map(move |column| (table_name.clone(), column))
            })
            .filter(|(table, column)| {
                column.copies.as_ref() == Some(name)
                    || (*table == name.table && column.name == name.column)
            });
        for (_, column) in copies {
            for json in every_options(column) {
                let mut options: Options = json.parse().map_err(|Unreadable| unreadable())?;
                match change {
                    Change::Add { colors, .. } => {
                        // Only a page misses it, which then shows it like the others.
                        if before.offers(choice) {
                            options.add(choice, &before.colors(choice));
                        } else {
                            options.add(choice, colors);
                        }
                    }
                    Change::Remove { .. } => options.remove(choice),
                    Change::Paint { colors, .. } => {
                        // Someone chose other colours for this page.
                        if options.offers(choice) && options.colors(choice) == before.colors(choice)
                        {
                            options.paint(choice, colors);
                        }
                    }
                }
                *json = options.to_json();
            }
        }
        Ok(())
    }
}

/// The options of a column, and those that pages use instead.
fn every_options(column: &mut Column) -> impl Iterator<Item = &mut String> {
    iter::once(&mut column.options).chain(column.pages.iter_mut().map(|page| &mut page.options))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::{Value, json};

    use super::*;
    use crate::{
        document::{Kind, Page},
        testing::{column, document, name},
    };

    const STATUS: &str = r##"{"widget":"TextBox","choices":["Active","Done"],"alignment":"left","choiceOptions":{"Active":{"fillColor":"#FFD5B5","fontBold":true}}}"##;

    fn status(options: &str, used: &[&str]) -> Column {
        let mut status = column("Status", "Choice", used);
        status.options = options.to_owned();
        status
    }

    fn projects(columns: Vec<Column>) -> Document {
        document(vec![("Projects", columns)])
    }

    fn colors(fill: &str, text: &str) -> Colors {
        Colors {
            fill: fill.parse().ok(),
            text: text.parse().ok(),
        }
    }

    fn add(choice: &str) -> Change {
        Change::Add {
            column: name("Projects.Status"),
            choice: choice.to_owned(),
            colors: Colors::default(),
        }
    }

    fn remove(choice: &str) -> Change {
        Change::Remove {
            column: name("Projects.Status"),
            choice: choice.to_owned(),
        }
    }

    fn paint(choice: &str, colors: Colors) -> Change {
        Change::Paint {
            column: name("Projects.Status"),
            choice: choice.to_owned(),
            colors,
        }
    }

    fn page(options: &str) -> Page {
        Page {
            id: 1,
            title: "Board".to_owned(),
            options: options.to_owned(),
        }
    }

    fn choices(options: &str) -> Vec<String> {
        let options: Options = options.parse().expect("readable");
        options.choices().map(str::to_owned).collect()
    }

    fn colors_of(options: &str, choice: &str) -> Colors {
        options.parse::<Options>().expect("readable").colors(choice)
    }

    #[test]
    fn adds_a_choice_wherever_there_is_a_copy_of_the_list() {
        let mut original = status(STATUS, &["Paused"]);
        original.pages = vec![page(r#"{"choices":["Done"]}"#)];
        let mut copy = status(STATUS, &["Paused"]);
        copy.copies = Some(name("Projects.Status"));
        let unrelated = status(STATUS, &[]);
        let before = document(vec![
            ("Projects", vec![original]),
            ("Projects_summary", vec![copy]),
            ("Tasks", vec![unrelated.clone()]),
        ]);

        let after = before.apply(&[add("Paused")]).expect("possible");

        let changed = after.column(&name("Projects.Status")).expect("still there");
        assert_eq!(choices(&changed.options), ["Active", "Done", "Paused"]);
        assert_eq!(choices(&changed.pages[0].options), ["Done", "Paused"]);
        let copy = after
            .column(&name("Projects_summary.Status"))
            .expect("still there");
        assert_eq!(copy.options, changed.options);
        assert_eq!(after.column(&name("Tasks.Status")), Some(&unrelated));
    }

    #[test]
    fn a_page_that_misses_a_choice_shows_it_like_the_column() {
        let mut original = status(STATUS, &["Active"]);
        original.pages = vec![page(r#"{"choices":["Done"]}"#)];
        let after = projects(vec![original])
            .apply(&[add("Active")])
            .expect("possible");
        let column = after.column(&name("Projects.Status")).expect("still there");
        assert_eq!(column.options, STATUS);
        assert_eq!(
            colors_of(&column.pages[0].options, "Active"),
            colors("#FFD5B5", "")
        );
    }

    #[test]
    fn does_not_remove_what_a_row_has() {
        let document = projects(vec![status(STATUS, &["Active", "Active"])]);
        assert_eq!(
            document.apply(&[remove("Done"), remove("Active")]),
            Err(ChangeError::InUse {
                column: name("Projects.Status"),
                choice: "Active".to_owned(),
                rows: 2,
            })
        );
    }

    #[test]
    fn paints_a_choice_except_where_it_has_colours_of_its_own() {
        let mut original = status(STATUS, &[]);
        let own = r##"{"choices":["Active"],"choiceOptions":{"Active":{"fillColor":"#000000"}}}"##;
        original.pages = vec![page(STATUS), page(own)];
        let after = projects(vec![original])
            .apply(&[paint("Active", colors("", "#ffffff"))])
            .expect("possible");
        let column = after.column(&name("Projects.Status")).expect("still there");
        let options: Value = serde_json::from_str(&column.options).expect("JSON");
        assert_eq!(
            options["choiceOptions"],
            json!({"Active": {"fontBold": true, "textColor": "#FFFFFF"}})
        );
        assert_eq!(column.pages[0].options, column.options);
        assert_eq!(column.pages[1].options, own);
    }

    #[test]
    fn refuses_what_does_not_fit_the_document() {
        let mut number = column("Status", "Numeric", &[]);
        let column = || name("Projects.Status");
        let result = |column: Column, change| projects(vec![column]).apply(&[change]).err();
        assert_eq!(
            projects(vec![]).apply(&[add("Done")]),
            Err(ChangeError::NoColumn { column: column() })
        );
        assert_eq!(
            result(number.clone(), add("Done")),
            Some(ChangeError::NoChoices { column: column() })
        );
        assert_eq!(
            result(status(STATUS, &[]), paint("Paused", Colors::default())),
            Some(ChangeError::NotOffered {
                column: column(),
                choice: "Paused".to_owned(),
            })
        );
        number.kind = Kind::Choice;
        for options in ["[1]", "{", r#"{"choices":"Done"}"#, r#"{"choices":[1]}"#] {
            number.options = options.to_owned();
            assert_eq!(
                result(number.clone(), add("Done")),
                Some(ChangeError::Unreadable { column: column() })
            );
        }
    }

    #[test]
    fn keeps_one_change_for_each_choice() {
        let green = || colors("#D0F4C5", "");
        let changes = [
            add("Paused"),
            paint("Active", Colors::default()),
            paint("Paused", green()),
            paint("Active", green()),
            remove("Done"),
        ];
        let amended = changes.into_iter().fold(Vec::new(), amend);
        let added = Change::Add {
            column: name("Projects.Status"),
            choice: "Paused".to_owned(),
            colors: green(),
        };
        assert_eq!(amended, [added, paint("Active", green()), remove("Done")]);
    }

    /// Few names, so that changes often hit something.
    fn choice() -> impl Strategy<Value = String> {
        prop::sample::select(vec!["Active", "Done", "Paused", "ä\"\\", "choices"])
            .prop_map(str::to_owned)
    }

    fn any_colors() -> impl Strategy<Value = Colors> {
        let color = prop::option::of("#[0-9A-Fa-f]{6}");
        (color.clone(), color).prop_map(|(fill, text)| Colors {
            fill: fill.and_then(|color| color.parse().ok()),
            text: text.and_then(|color| color.parse().ok()),
        })
    }

    fn any_change() -> impl Strategy<Value = Change> {
        prop_oneof![
            (choice(), any_colors()).prop_map(|(choice, colors)| Change::Add {
                column: name("Projects.Status"),
                choice,
                colors,
            }),
            choice().prop_map(|choice| remove(&choice)),
            (choice(), any_colors()).prop_map(|(choice, colors)| paint(&choice, colors)),
        ]
    }

    fn any_json() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::from),
            any::<i64>().prop_map(Value::from),
            ".{0,8}".prop_map(Value::from),
        ];
        leaf.prop_recursive(2, 8, 3, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..3).prop_map(Value::from),
                prop::collection::vec((".{0,4}", inner), 0..3)
                    .prop_map(|entries| Value::Object(entries.into_iter().collect())),
            ]
        })
    }

    prop_compose! {
        /// Options as Grist writes them, among others that this app knows nothing about.
        fn any_options()(
            others in prop::collection::vec(("[a-z]{1,6}", any_json()), 0..4),
            choices in prop::option::of(prop::collection::vec(choice(), 0..4)),
            styles in prop::option::of(prop::collection::vec(
                (choice(), any_colors(), any::<bool>()), 0..4,
            )),
        ) -> Value {
            let mut options: serde_json::Map<_, _> = others
                .into_iter()
                .filter(|(key, _)| key != "choices")
                .collect();
            if let Some(choices) = choices {
                options.insert("choices".to_owned(), choices.into());
            }
            if let Some(styles) = styles {
                let styles = styles.into_iter().map(|(choice, colors, bold)| {
                    let mut style = json!({"fontBold": bold});
                    if let Some(fill) = colors.fill {
                        style["fillColor"] = json!(fill);
                    }
                    (choice, style)
                });
                options.insert("choiceOptions".to_owned(), Value::Object(styles.collect()));
            }
            Value::Object(options)
        }
    }

    /// Everything but choices and colours, in its order.
    fn untouched(options: &Value) -> String {
        let mut options = options.as_object().expect("an object").clone();
        options.shift_remove("choices");
        options.shift_remove("choiceOptions");
        Value::Object(options).to_string()
    }

    proptest! {
        #[test]
        fn never_changes_another_option(
            options in any_options(),
            changes in prop::collection::vec(any_change(), 1..6),
        ) {
            let before = projects(vec![status(&options.to_string(), &["Done"])]);
            // Some do not fit. Those must not have an effect either.
            let mut after = before.clone();
            for change in &changes {
                if let Ok(next) = after.apply(std::slice::from_ref(change)) {
                    after = next;
                }
            }
            let mut column = after.column(&name("Projects.Status")).expect("still there").clone();
            let result: Value = serde_json::from_str(&column.options).expect("JSON");
            prop_assert_eq!(untouched(&result), untouched(&options));

            // A choice that no change is about keeps its place and its style.
            let about = |choice: &str| changes.iter().any(|change| change.subject().1 == choice);
            let others = |options: &Value| -> Vec<Value> {
                let choices = options["choices"].as_array().into_iter().flatten();
                choices
                    .filter_map(Value::as_str)
                    .filter(|choice| !about(choice))
                    .map(|choice| json!([choice, options["choiceOptions"][choice]]))
                    .collect()
            };
            prop_assert_eq!(others(&result), others(&options));

            // Nothing but the options is different.
            column.options = options.to_string();
            prop_assert_eq!(projects(vec![column]), before);
        }

        #[test]
        fn repeating_a_change_makes_no_difference(options in any_options(), change in any_change()) {
            let before = projects(vec![status(&options.to_string(), &["Done"])]);
            if let Ok(once) = before.apply(std::slice::from_ref(&change)) {
                prop_assert_eq!(once.apply(&[change]), Ok(once));
            }
        }
    }
}
