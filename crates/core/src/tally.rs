//! Counts what is in the cells of a column, without keeping them.

use std::{
    collections::{BTreeMap, HashSet, hash_map::DefaultHasher},
    hash::{Hash as _, Hasher as _},
    iter,
};

use serde_json::Value;

use crate::document::{Cells, Kind, Pattern, Text};

/// Fewer texts than this say nothing about what a column is for.
const ENOUGH_TO_COMPARE: u32 = 3;
/// A column of choices offers no more than this, or it would not help to choose.
const MOST_CHOICES: u32 = 12;
/// How often each choice is used on average, at least.
const LEAST_REPEATS: u32 = 5;
/// Longer texts are no choices, in characters.
const LONGEST_CHOICE: usize = 40;
/// Longer numbers are rather identifiers, in digits. A number could not hold all of them either.
const LONGEST_NUMBER: usize = 15;

/// A cell, as SQLite has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell<'a> {
    /// Nothing.
    Null,
    /// A number without decimals, also for toggles and references.
    Integer(i64),
    /// A number.
    Real(f64),
    /// Text, or a list as JSON.
    Text(&'a str),
    /// Anything else, as Python's `marshal` writes it.
    Blob(&'a [u8]),
}

/// Counts the cells of one column.
#[derive(Debug, Clone)]
pub struct Tally {
    kind: Kind,
    cells: Cells,
    seen: HashSet<u64>,
    texts: BTreeMap<String, u32>,
    numbers: u32,
    dates: u32,
    choices: u32,
    filled: u32,
}

/// What a cell means in a column of a certain kind.
enum Meaning<'a> {
    Empty,
    Error,
    Fits,
    /// A list, whose entries belong there.
    List(Vec<Value>),
    /// A text where something else belongs.
    Stray(&'a str),
    Misfit,
}

impl Tally {
    /// Starts to count for a column of this kind.
    #[must_use]
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            cells: Cells::default(),
            seen: HashSet::new(),
            texts: BTreeMap::new(),
            numbers: 0,
            dates: 0,
            choices: 0,
            filled: 0,
        }
    }

    /// Counts a cell.
    pub fn add(&mut self, cell: Cell<'_>) {
        let meaning = self.interpret(cell);
        if !matches!(meaning, Meaning::Empty | Meaning::Error) {
            increase(&mut self.filled);
            if self.seen.insert(fingerprint(cell)) {
                increase(&mut self.cells.distinct);
            }
        }
        match meaning {
            Meaning::Empty => increase(&mut self.cells.empty),
            Meaning::Error => increase(&mut self.cells.errors),
            Meaning::Misfit => increase(&mut self.cells.misfits),
            Meaning::Stray(text) => {
                increase(&mut self.cells.misfits);
                if self.kind.has_choices() || self.kind.refers_to().is_some() {
                    self.count_texts(iter::once(text));
                }
            }
            Meaning::List(entries) => {
                for _ in &entries {
                    increase(&mut self.cells.entries);
                }
                if self.kind.has_choices() {
                    // A row counts once, even if it has the same choice twice.
                    let texts: HashSet<_> = entries.iter().filter_map(Value::as_str).collect();
                    self.count_texts(texts.into_iter());
                }
            }
            Meaning::Fits => {
                if let Cell::Text(text) = cell {
                    if self.kind.has_choices() {
                        self.count_texts(iter::once(text));
                    } else {
                        self.compare(text);
                    }
                }
            }
        }
    }

    /// Says what was found.
    #[must_use]
    pub fn finish(self) -> Cells {
        let pattern = if self.kind != Kind::Text || self.filled < ENOUGH_TO_COMPARE {
            None
        } else if self.numbers == self.filled {
            Some(Pattern::Numbers)
        } else if self.dates == self.filled {
            Some(Pattern::Dates)
        } else if self.choices == self.filled
            && (2..=MOST_CHOICES).contains(&self.cells.distinct)
            && self.filled >= self.cells.distinct.saturating_mul(LEAST_REPEATS)
        {
            Some(Pattern::Repeats)
        } else {
            None
        };
        let texts = self
            .texts
            .into_iter()
            .map(|(text, rows)| Text { text, rows })
            .collect();
        Cells {
            texts,
            pattern,
            ..self.cells
        }
    }

    fn interpret<'a>(&self, cell: Cell<'a>) -> Meaning<'a> {
        match (&self.kind, cell) {
            // Grist writes the row 0 for a reference to nothing.
            (_, Cell::Null | Cell::Text("")) | (Kind::Reference { .. }, Cell::Integer(0)) => {
                Meaning::Empty
            }
            (_, Cell::Blob(blob)) if is_error(blob) => Meaning::Error,
            (
                Kind::ChoiceList | Kind::ReferenceList { .. } | Kind::Attachments,
                Cell::Text(text),
            ) => match serde_json::from_str(text) {
                Ok(Value::Array(entries)) if entries.is_empty() => Meaning::Empty,
                Ok(Value::Array(entries)) => Meaning::List(entries),
                Ok(_) | Err(_) => Meaning::Stray(text),
            },
            (Kind::Any | Kind::Unknown { .. }, _)
            | (Kind::Text | Kind::Choice, Cell::Text(_))
            | (Kind::Toggle, Cell::Integer(0 | 1))
            | (
                Kind::Numeric
                | Kind::Integer
                | Kind::Date
                | Kind::DateTime
                | Kind::Reference { .. },
                Cell::Integer(_) | Cell::Real(_),
            )
            // Numbers that SQLite would change, such as "not a number".
            | (Kind::Numeric | Kind::Integer, Cell::Blob([b'g' | b'f' | b'i', ..])) => {
                Meaning::Fits
            }
            (_, Cell::Text(text)) => Meaning::Stray(text),
            (_, Cell::Integer(_) | Cell::Real(_) | Cell::Blob(_)) => Meaning::Misfit,
        }
    }

    fn count_texts<'a>(&mut self, texts: impl Iterator<Item = &'a str>) {
        // Grist shows a blank entry of a list as such, but there is no choice to add for it.
        for text in texts.filter(|text| !text.trim().is_empty()) {
            if let Some(rows) = self.texts.get_mut(text) {
                increase(rows);
            } else {
                self.texts.insert(text.to_owned(), 1);
            }
        }
    }

    fn compare(&mut self, text: &str) {
        if is_number(text) {
            increase(&mut self.numbers);
        }
        if is_date(text) {
            increase(&mut self.dates);
        }
        if text.chars().count() <= LONGEST_CHOICE && !text.contains('\n') {
            increase(&mut self.choices);
        }
    }
}

const fn increase(count: &mut u32) {
    *count = count.saturating_add(1);
}

fn fingerprint(cell: Cell<'_>) -> u64 {
    let mut hasher = DefaultHasher::new();
    match cell {
        Cell::Null => {}
        Cell::Integer(value) => value.hash(&mut hasher),
        Cell::Real(value) => value.to_bits().hash(&mut hasher),
        Cell::Text(value) => value.hash(&mut hasher),
        Cell::Blob(value) => value.hash(&mut hasher),
    }
    hasher.finish()
}

/// Whether this is a list that starts with "E", which Grist writes for a formula that failed.
const fn is_error(blob: &[u8]) -> bool {
    // A list, its length, then a text with one byte. Text has another letter in older documents.
    matches!(
        blob,
        [b'[', _, _, _, _, b'u' | b's' | b't', 1, 0, 0, 0, b'E', ..]
    )
}

/// Whether a text loses nothing as a number. "00501" would lose its zeros.
fn is_number(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, "0"));
    let are_digits =
        |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    are_digits(whole)
        && are_digits(decimals)
        && (whole == "0" || !whole.starts_with('0'))
        && digits.len() <= LONGEST_NUMBER
}

/// Whether a text is a date such as "2025-03-31", "31.3.2025" or "3/31/2025".
fn is_date(text: &str) -> bool {
    let parts: Vec<_> = text
        .split(['-', '.', '/'])
        .map(|part| {
            let number = part.parse::<u32>().ok()?;
            part.bytes()
                .all(|byte| byte.is_ascii_digit())
                .then_some((part.len(), number))
        })
        .collect();
    let is_day_and_month = |one: u32, other: u32| {
        (1..=31).contains(&one.max(other)) && (1..=12).contains(&one.min(other))
    };
    match parts.as_slice() {
        [Some((4, _)), Some((1..=2, one)), Some((1..=2, other))]
        | [Some((1..=2, one)), Some((1..=2, other)), Some((4, _))] => {
            is_day_and_month(*one, *other)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(kind: &str, cells: &[Cell<'_>]) -> Cells {
        let mut tally = Tally::new(kind.into());
        for cell in cells {
            tally.add(*cell);
        }
        tally.finish()
    }

    fn texts(texts: &[&str]) -> Cells {
        let cells: Vec<_> = texts.iter().copied().map(Cell::Text).collect();
        tally("Text", &cells)
    }

    fn found(cells: &Cells) -> Vec<(&str, u32)> {
        cells
            .texts
            .iter()
            .map(|Text { text, rows }| (text.as_str(), *rows))
            .collect()
    }

    // Copied from a document that Grist made.
    const TYPE_ERROR: &[u8] = b"[\x02\0\0\0u\x01\0\0\0Eu\x09\0\0\0TypeError";

    #[test]
    fn counts_text_among_numbers_without_keeping_it() {
        let cells = tally(
            "Numeric",
            &[
                Cell::Integer(7),
                Cell::Text("about 3"),
                Cell::Real(2.5),
                Cell::Null,
            ],
        );
        assert_eq!((cells.misfits, cells.empty, cells.distinct), (1, 1, 3));
        assert_eq!(found(&cells), []);
    }

    #[test]
    fn tells_errors_from_other_values() {
        let not_a_number = [b'g', 0, 0, 0, 0, 0, 0, 0xf8, 0x7f];
        let cells = tally(
            "Numeric",
            &[Cell::Blob(TYPE_ERROR), Cell::Blob(&not_a_number)],
        );
        assert_eq!((cells.errors, cells.misfits), (1, 0));
        // A list with a text that only starts like the mark of an error.
        let list = b"[\x01\0\0\0u\x02\0\0\0Ed";
        assert_eq!(tally("Any", &[Cell::Blob(list)]).errors, 0);
    }

    #[test]
    fn keeps_texts_where_a_reference_belongs() {
        let cells = tally(
            "Ref:People",
            &[Cell::Integer(1), Cell::Text("Margaret"), Cell::Integer(0)],
        );
        assert_eq!((cells.misfits, cells.empty), (1, 1));
        assert_eq!(found(&cells), [("Margaret", 1)]);
    }

    #[test]
    fn counts_each_entry_of_a_list() {
        let cells = tally(
            "ChoiceList",
            &[
                Cell::Text(r#"["Ada","Grace","Ada"]"#),
                Cell::Text(r#"["Grace"," "]"#),
                Cell::Text("[]"),
                Cell::Text("Dennis"),
            ],
        );
        assert_eq!(found(&cells), [("Ada", 1), ("Dennis", 1), ("Grace", 2)]);
        assert_eq!((cells.entries, cells.empty, cells.misfits), (5, 1, 1));
    }

    #[test]
    fn suggests_a_type_only_if_every_text_fits() {
        assert_eq!(
            texts(&["2024", "-3", "0.5"]).pattern,
            Some(Pattern::Numbers)
        );
        assert_eq!(texts(&["10001", "00501", "10002"]).pattern, None);
        assert_eq!(texts(&["1", "2", "about 3"]).pattern, None);
        assert_eq!(texts(&["1", "2"]).pattern, None);
        assert_eq!(texts(&["1234567890123456"; 3]).pattern, None);
        assert_eq!(
            texts(&["2025-03-31", "31.3.2025", "3/31/2025"]).pattern,
            Some(Pattern::Dates)
        );
        assert_eq!(texts(&["2025-13-31", "2025-13-32", "1-2"]).pattern, None);
    }

    #[test]
    fn suggests_choices_for_few_texts_that_repeat() {
        let open_or_done = |times| ["open", "done"].repeat(times);
        assert_eq!(texts(&open_or_done(5)).pattern, Some(Pattern::Repeats));
        assert_eq!(texts(&open_or_done(4)).pattern, None);
        assert_eq!(texts(&["same"; 20]).pattern, None);
    }
}
