//! Aligns legacy and target records by business key and compares them field by field.
//! Deterministic throughout: the same inputs and rules always give the same differences.

mod align;
mod error;
mod key;
mod totals;
mod value;

pub use align::{Comparison, Difference, DifferenceKind, RecordStream, Summary};
pub use error::{CompareError, Side};
pub use key::{KeyBuffer, KeyOrder};
pub use totals::{ControlTotals, TotalsComparison};
pub use value::{Mismatch, Value};
