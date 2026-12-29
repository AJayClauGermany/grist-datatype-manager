//! `app-core` for the browser. Keep functions to one line that delegates to `app-core`.

#![expect(
    clippy::missing_errors_doc,
    reason = "the error of every function here only means that converting the result failed"
)]

pub mod outcome;

use app_core::{About, Change, ChangeError, Comparison, Document, Review, TablePair};
use tsify::{Ts, Tsify};
use wasm_bindgen::{JsError, prelude::wasm_bindgen};

/// See `app_core::about`.
#[wasm_bindgen]
pub fn about() -> Result<Ts<About>, JsError> {
    Ok(app_core::about().into_ts()?)
}

outcomes! {
    /// What `review` returns.
    ReviewOutcome = Result<Review, ChangeError>;
    /// What `compare` returns.
    ComparisonOutcome = Result<Comparison, ChangeError>;
    /// What `apply` returns.
    DocumentOutcome = Result<Document, ChangeError>;
}

/// See `app_core::review`.
#[wasm_bindgen]
pub fn review(
    document: &Ts<Document>,
    changes: Vec<Ts<Change>>,
) -> Result<Ts<ReviewOutcome>, JsError> {
    Ok(ReviewOutcome::from(app_core::review(&document.to_rust()?, &all(changes)?)).into_ts()?)
}

/// See `app_core::amend`.
#[wasm_bindgen]
pub fn amend(changes: Vec<Ts<Change>>, change: &Ts<Change>) -> Result<Vec<Ts<Change>>, JsError> {
    let changes = app_core::amend(all(changes)?, change.to_rust()?);
    Ok(changes
        .iter()
        .map(Tsify::into_ts)
        .collect::<Result<_, _>>()?)
}

/// See `app_core::compare`.
#[wasm_bindgen]
pub fn compare(
    document: &Ts<Document>,
    changes: Vec<Ts<Change>>,
    other: Option<Ts<Document>>,
    tables: Option<Ts<TablePair>>,
) -> Result<Ts<ComparisonOutcome>, JsError> {
    let other = other.map(|other| other.to_rust()).transpose()?;
    let tables = tables.map(|tables| tables.to_rust()).transpose()?;
    let result = app_core::compare(
        &document.to_rust()?,
        &all(changes)?,
        other.as_ref(),
        tables.as_ref(),
    );
    Ok(ComparisonOutcome::from(result).into_ts()?)
}

/// See `app_core::Document::apply`. On the desktop, saving a file does this.
#[wasm_bindgen]
pub fn apply(
    document: &Ts<Document>,
    changes: Vec<Ts<Change>>,
) -> Result<Ts<DocumentOutcome>, JsError> {
    Ok(DocumentOutcome::from(document.to_rust()?.apply(&all(changes)?)).into_ts()?)
}

fn all<T: Tsify + serde::de::DeserializeOwned>(values: Vec<Ts<T>>) -> Result<Vec<T>, JsError>
where
    T::JsType: wasm_bindgen::JsCast + Clone,
{
    Ok(values
        .into_iter()
        .map(|value| value.to_rust())
        .collect::<Result<_, _>>()?)
}

/// Runs once, when the module loads. Panics and logs go to the browser's console.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
    wasm_tracing::set_as_global_default();
}
