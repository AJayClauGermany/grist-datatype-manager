//! How long parts of a formula take, in microseconds.
//!
//! Measured with Grist's own engine, on tables with 1,000 and 4,000 rows. See the design of
//! `document-review` in `openspec`.

use std::time::Duration;

/// Starting a formula, and storing its result.
pub(super) const CELL: f64 = 2.0;
/// Reading a column of a row.
pub(super) const READ: f64 = 0.8;
/// Turning a reference into a row.
pub(super) const REFERENCE: f64 = 0.4;
/// Reading a column of many rows, for each of them.
pub(super) const READ_MANY: f64 = 0.6;
/// Going on to the next row or entry.
pub(super) const STEP: f64 = 0.2;
/// Finding rows by their values.
pub(super) const LOOKUP: f64 = 10.0;
/// Waiting for another row, which then starts too.
pub(super) const WAIT: f64 = 30.0;
/// Calling a function.
pub(super) const CALL: f64 = 0.3;
/// Calling a function such as `SUM`, which looks at each value.
pub(super) const STATISTIC: f64 = 5.0;
/// Looking at one value there.
pub(super) const STATISTIC_STEP: f64 = 0.5;
/// `NOW` or `TODAY`.
pub(super) const CLOCK: f64 = 20.0;
/// `DATEVALUE`, which tries many ways to write a date.
pub(super) const PARSE_DATE: f64 = 45.0;
/// `PREVIOUS` or `NEXT`.
pub(super) const NEIGHBOUR: f64 = 150.0;
/// `RANK`.
pub(super) const RANK: f64 = 32.0;
/// `RECORD`, without the columns.
pub(super) const RECORD: f64 = 33.0;
/// Each column in `RECORD`.
pub(super) const RECORD_COLUMN: f64 = 4.0;

/// Rounds to a number that can be shown.
pub(crate) fn whole(number: f64) -> u32 {
    Duration::try_from_secs_f64(number + 0.5).map_or(u32::MAX, |number| {
        u32::try_from(number.as_secs()).unwrap_or(u32::MAX)
    })
}
