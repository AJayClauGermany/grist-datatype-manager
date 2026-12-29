//! What a Grist document consists of. Rows are counted, but not kept.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A Grist document, as far as this app is concerned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Document {
    /// The name of the file, without ".grist".
    pub name: String,
    /// Its tables, in the order in which they were made. Those of Grist itself are left out.
    pub tables: Vec<Table>,
}

/// A table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Table {
    /// What formulas call it.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// How many rows it has.
    pub rows: u32,
    /// The table that it sums up, if it is a summary table.
    pub summarizes: Option<String>,
    /// Its columns, in the order in which Grist shows them.
    pub columns: Vec<Column>,
}

/// A column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Column {
    /// Its row in Grist's list of columns.
    pub id: u32,
    /// What formulas call it.
    pub name: String,
    /// What people call it.
    pub label: String,
    /// What it is there for.
    pub role: Role,
    /// Which values belong in it.
    pub kind: Kind,
    /// What calculates it, if anything does.
    pub formula: Option<Formula>,
    /// How Grist shows it, as JSON. Also contains the choices.
    pub options: String,
    /// Pages that show it in their own way.
    pub pages: Vec<Page>,
    /// The column that a summary table groups by, which this one is a copy of.
    pub copies: Option<ColumnName>,
    /// What was found in its cells.
    pub cells: Cells,
}

/// Where to find a column.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct ColumnName {
    /// The table that it is in.
    pub table: String,
    /// What formulas call it.
    pub column: String,
}

impl fmt::Display for ColumnName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.table, self.column)
    }
}

/// What a column is there for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Role {
    /// Someone made it, and Grist shows it.
    Content,
    /// Grist made it, to decide whether a conditional style applies.
    Style,
}

/// Which values belong in a column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Kind {
    /// Any value.
    Any,
    /// Text.
    Text,
    /// A number, with or without decimals.
    Numeric,
    /// A number without decimals.
    Integer,
    /// Yes or no.
    Toggle,
    /// A day.
    Date,
    /// A day and a time.
    DateTime,
    /// One of the choices of the column.
    Choice,
    /// Several of the choices of the column.
    ChoiceList,
    /// A row of another table.
    Reference {
        /// The other table.
        table: String,
    },
    /// Several rows of another table.
    ReferenceList {
        /// The other table.
        table: String,
    },
    /// Files.
    Attachments,
    /// Something that this app does not know.
    Unknown {
        /// What Grist calls it.
        name: String,
    },
}

impl From<&str> for Kind {
    /// Reads what Grist calls a type, such as "Ref:People".
    fn from(name: &str) -> Self {
        let (base, table) = name.split_once(':').unwrap_or((name, ""));
        match base {
            "Any" => Self::Any,
            "Text" => Self::Text,
            "Numeric" => Self::Numeric,
            "Int" => Self::Integer,
            "Bool" => Self::Toggle,
            "Date" => Self::Date,
            "DateTime" => Self::DateTime,
            "Choice" => Self::Choice,
            "ChoiceList" => Self::ChoiceList,
            "Ref" => Self::Reference {
                table: table.to_owned(),
            },
            "RefList" => Self::ReferenceList {
                table: table.to_owned(),
            },
            "Attachments" => Self::Attachments,
            _ => Self::Unknown {
                name: name.to_owned(),
            },
        }
    }
}

impl Kind {
    /// Whether the column offers choices.
    #[must_use]
    pub const fn has_choices(&self) -> bool {
        matches!(self, Self::Choice | Self::ChoiceList)
    }

    /// The table that the column refers to, if it does.
    #[must_use]
    pub fn refers_to(&self) -> Option<&str> {
        match self {
            Self::Reference { table } | Self::ReferenceList { table } => Some(table),
            Self::Any
            | Self::Text
            | Self::Numeric
            | Self::Integer
            | Self::Toggle
            | Self::Date
            | Self::DateTime
            | Self::Choice
            | Self::ChoiceList
            | Self::Attachments
            | Self::Unknown { .. } => None,
        }
    }
}

/// What calculates a column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Formula {
    /// The formula, in Python.
    pub code: String,
    /// When it is calculated.
    pub runs: Runs,
}

/// When a formula is calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Runs {
    /// Whenever something changes that it reads, for each row.
    Always,
    /// Once for a new row, or when chosen columns change. People can overwrite the result.
    OnTrigger,
}

/// A page with settings of its own for a column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Page {
    /// Its row in Grist's list of fields.
    pub id: u32,
    /// What people call the page.
    pub title: String,
    /// Used instead of the options of the column.
    pub options: String,
}

/// What was found in the cells of a column.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Cells {
    /// Cells without a value.
    pub empty: u32,
    /// Cells whose formula failed.
    pub errors: u32,
    /// Cells with a value that does not belong in this kind of column.
    pub misfits: u32,
    /// How many different values there are.
    pub distinct: u32,
    /// How many entries all lists have together.
    pub entries: u32,
    /// The values, if this column has choices. If it refers to a table, texts that match no row.
    pub texts: Vec<Text>,
    /// What all of its texts have in common.
    pub pattern: Option<Pattern>,
}

/// A text, and how often it is there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Text {
    /// The text.
    pub text: String,
    /// The number of rows that have it.
    pub rows: u32,
}

/// What all texts of a column have in common.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Pattern {
    /// They are numbers.
    Numbers,
    /// They are dates.
    Dates,
    /// They repeat a few short texts.
    Repeats,
}

impl Document {
    /// Finds a column.
    #[must_use]
    pub fn column(&self, name: &ColumnName) -> Option<&Column> {
        self.table(&name.table)?.column(&name.column)
    }

    /// Finds a table.
    #[must_use]
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// Every column, with the table that it is in.
    pub fn columns(&self) -> impl Iterator<Item = (&Table, &Column)> {
        self.tables
            .iter()
            .flat_map(|table| table.columns.iter().map(move |column| (table, column)))
    }
}

impl Table {
    /// Finds a column.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name == name)
    }

    /// Names one of its columns.
    #[must_use]
    pub fn name_of(&self, column: &Column) -> ColumnName {
        ColumnName {
            table: self.name.clone(),
            column: column.name.clone(),
        }
    }
}
