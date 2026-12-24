//! Streams fixed-length records from any byte source through one reused buffer.
//! Memory use is one record, whatever the size of the file.

use std::io::{ErrorKind, Read};

use crate::decode::DecodedRecord;
use crate::error::{ReadError, RecordError};
use crate::plan::Plan;

/// Most consecutive interrupted reads tolerated before giving up.
/// Bounds the retry loop so a misbehaving source cannot spin forever.
const MAX_INTERRUPTS: u32 = 64;

/// Reader of consecutive fixed-length records.
/// Each call to `next_record` overwrites the previous record's bytes.
#[derive(Debug)]
pub struct FixedRecords<R> {
    /// The byte source.
    source: R,
    /// Buffer holding the current record.
    buffer: Vec<u8>,
    /// Number of complete records returned so far.
    count: u64,
}

impl<R: Read> FixedRecords<R> {
    /// Creates a reader of records of `record_length` bytes from `source`.
    /// Fails with `ZeroLength` when the length is zero, since no record could be read.
    pub fn new(source: R, record_length: usize) -> Result<Self, ReadError> {
        if record_length == 0 {
            return Err(ReadError::ZeroLength);
        }
        Ok(Self {
            source,
            buffer: vec![0; record_length],
            count: 0,
        })
    }

    /// Returns the number of complete records read so far.
    /// After an error it is the number of the last good record.
    #[must_use]
    pub const fn records_read(&self) -> u64 {
        self.count
    }

    /// Reads the next record, or returns `None` at a clean end of input.
    /// Fails with `TruncatedRecord` when the input ends partway through a record.
    pub fn next_record(&mut self) -> Result<Option<&[u8]>, ReadError> {
        let mut filled = 0_usize;
        let mut interrupts = 0_u32;
        while filled < self.buffer.len() {
            let target = self.buffer.get_mut(filled..).unwrap_or_default();
            match self.source.read(target) {
                Ok(0) if filled == 0 => return Ok(None),
                Ok(0) => return Err(ReadError::TruncatedRecord { length: filled }),
                Ok(read) => {
                    filled = filled.saturating_add(read);
                    interrupts = 0;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {
                    interrupts = interrupts.saturating_add(1);
                    if interrupts > MAX_INTERRUPTS {
                        return Err(ReadError::TooManyInterrupts);
                    }
                }
                Err(error) => return Err(ReadError::Io(error.kind())),
            }
        }
        self.count = self.count.saturating_add(1);
        Ok(Some(&self.buffer))
    }
}

/// Failure while reading and decoding the next record.
/// Distinguishes input problems from records that do not fit the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum StreamError {
    /// The input could not be read.
    Read(ReadError),
    /// A record could not be decoded as a whole.
    Record(RecordError),
}

impl core::fmt::Display for StreamError {
    /// Writes the underlying error's single-line description.
    /// No record content is included.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Read(error) => error.fmt(formatter),
            Self::Record(error) => error.fmt(formatter),
        }
    }
}

impl core::error::Error for StreamError {}

/// Reads fixed-length records and decodes each with a plan.
/// Combines `FixedRecords` and `Plan::decode` into one call per record.
#[derive(Debug)]
pub struct DecodingReader<'plan, R> {
    /// Source of record bytes.
    records: FixedRecords<R>,
    /// Plan used to decode each record.
    plan: &'plan Plan,
}

impl<'plan, R: Read> DecodingReader<'plan, R> {
    /// Creates a reader of records of the plan's length from `source`.
    /// Fails with `ZeroLength` when the plan's record length is zero.
    pub fn new(source: R, plan: &'plan Plan) -> Result<Self, ReadError> {
        Ok(Self {
            records: FixedRecords::new(source, plan.record_length())?,
            plan,
        })
    }

    /// Returns the plan records are decoded with.
    /// Cells of every decoded record line up with its slots.
    #[must_use]
    pub const fn plan(&self) -> &'plan Plan {
        self.plan
    }

    /// Returns the number of complete records read so far.
    /// Used to locate a record in reports by its position in the file.
    #[must_use]
    pub const fn records_read(&self) -> u64 {
        self.records.records_read()
    }

    /// Reads and decodes the next record into `output`.
    /// Returns `false` at a clean end of input.
    pub fn next_into(&mut self, output: &mut DecodedRecord) -> Result<bool, StreamError> {
        match self.records.next_record().map_err(StreamError::Read)? {
            Some(bytes) => {
                self.plan
                    .decode(bytes, output)
                    .map_err(StreamError::Record)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}
