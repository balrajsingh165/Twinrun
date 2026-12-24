//! Decodes fixed-length mainframe records into typed cells using a resolved copybook layout.
//! A layout is compiled once into a plan; each record is then decoded in one allocation-free pass.

mod decode;
mod error;
mod plan;
mod reader;

pub use decode::{Cell, CellError, DecodedRecord};
pub use error::{PlanError, PlanErrorKind, ReadError, RecordError};
pub use plan::{ByteCoverage, Decoder, MAX_SLOTS, Options, Plan, Scope, Slot};
pub use reader::{DecodingReader, FixedRecords, StreamError};
