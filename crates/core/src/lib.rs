//! Application logic, independent of how it is delivered.
//!
//! Put behaviour here and keep the crates that expose it (`app-cli`, `app-desktop`) thin.

mod about;
mod change;
mod compare;
mod document;
mod formula;
mod options;
mod review;
mod tally;
#[cfg(test)]
mod testing;

pub use about::{About, about};
pub use change::{Change, ChangeError, amend};
pub use compare::{ColumnComparison, Comparison, Difference, TableComparison, TablePair, compare};
pub use document::{
    Cells, Column, ColumnName, Document, Formula, Kind, Page, Pattern, Role, Runs, Table, Text,
};
pub use formula::{Fault, Reach, Slow};
pub use options::{Color, Colors, NotAColor};
pub use review::{
    ChoiceReview, ChoicesReview, ColumnReview, FormulaReview, Link, Missing, Read, Review,
    TableReview, Weight, review,
};
pub use tally::{Cell, Tally};
