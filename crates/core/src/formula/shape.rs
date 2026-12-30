//! What the parts of a formula are.

use ruff_python_ast::{ExprLambda, StmtFunctionDef};

use super::Reach;
use crate::document::Table;

/// What part of a formula is, as far as it matters here.
#[derive(Debug, Clone)]
pub(super) enum Shape<'a> {
    /// A value that says nothing about tables.
    Unknown,
    /// A table itself, such as `Tasks`.
    Table(&'a Table),
    /// A row.
    Record(&'a Table, Reach),
    /// Some rows, and how many.
    Records(&'a Table, Reach, f64),
    /// Some values, and how many.
    List(Box<Self>, f64),
    /// Values that are different things.
    Tuple(Vec<Self>),
    /// `lookupRecords`, or else `lookupOne`.
    Lookup { table: &'a Table, is_one: bool },
    /// `find` of some rows.
    Finder(&'a Table, Reach),
    /// A method that returns this.
    Method(Box<Self>),
    /// A function that the formula defines.
    Function(Function<'a>),
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Function<'a> {
    Lambda(&'a ExprLambda),
    Definition(&'a StmtFunctionDef),
}

/// What a value is that comes from one of several. The first one that says anything counts.
pub(super) fn join(shapes: Vec<Shape<'_>>) -> Shape<'_> {
    shapes
        .into_iter()
        .find(|shape| !matches!(shape, Shape::Unknown))
        .unwrap_or(Shape::Unknown)
}
