//! Resolves entries into a record layout: a tree of fields with types, offsets and sizes.
//! The tree is an index arena built with a level stack, so no pass recurses.

use core::error::Error;
use core::fmt;

use crate::entry::{Entry, Occurs, STANDALONE_LEVEL, SignPosition, Usage, parse_entries};
use crate::error::{ParseError, ParseErrorKind};
use crate::lexer::{SourceFormat, tokenize};
use crate::picture::Picture;

/// Largest accepted record length, in bytes, including every occurrence of every table.
/// Bounds arithmetic and allocation driven by `OCCURS` counts from untrusted input.
pub const MAX_RECORD_BYTES: usize = 16 * 1024 * 1024;

/// Largest number of digits a binary item may declare.
/// Eighteen digits are the most that fit an eight-byte binary field.
const MAX_BINARY_DIGITS: u32 = 18;

/// Level number of a record description entry.
/// It starts a new record, like level 77.
const RECORD_LEVEL: u8 = 1;

/// Index of a field within its layout.
/// Parents always have smaller indices than their children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldId(usize);

impl FieldId {
    /// Returns the position of the field in `Layout::fields`.
    /// Fields are numbered in source order from zero.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

/// How a numeric item is stored.
/// Each variant matches one decoder in `twinrun-codec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumericStorage {
    /// Display numeric, one digit per byte, with the given sign position.
    Zoned(SignPosition),
    /// Packed decimal.
    Packed,
    /// Binary truncated to picture digits (`COMP`, `COMP-4`, `BINARY`).
    Binary,
    /// Binary using its full width (`COMP-5`).
    NativeBinary,
}

/// The type of an elementary item.
/// Lengths are in characters; `Field::size` holds the byte count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Elementary {
    /// `PIC X`, or a mix of `X`, `A` and `9`.
    Alphanumeric {
        /// Number of characters.
        length: u32,
    },
    /// `PIC A`.
    Alphabetic {
        /// Number of characters.
        length: u32,
    },
    /// A numeric-edited or alphanumeric-edited picture.
    Edited {
        /// Number of characters.
        length: u32,
    },
    /// `PIC N` or `PIC G`: two bytes per character.
    National {
        /// Number of characters.
        length: u32,
    },
    /// A numeric item.
    Numeric {
        /// Number of digits.
        digits: u32,
        /// Number of digits after the implied decimal point.
        scale: u32,
        /// Whether the picture starts with `S`.
        signed: bool,
        /// Storage format.
        storage: NumericStorage,
    },
    /// `COMP-1`: four-byte floating point.
    Float32,
    /// `COMP-2`: eight-byte floating point.
    Float64,
}

/// Whether a field is a group or an elementary item.
/// Groups have subordinate fields and no picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// A group of subordinate fields.
    Group,
    /// An elementary item of the given type.
    Elementary(Elementary),
}

/// One resolved field of a record layout.
/// Offsets are absolute from the start of the record, for the first occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// Data name in upper case, or `None` for `FILLER`.
    pub name: Option<String>,
    /// Level number as written.
    pub level: u8,
    /// One-based source line of the entry.
    pub line: u32,
    /// Group or elementary type.
    pub kind: FieldKind,
    /// Byte offset of the first occurrence from the start of the record.
    pub offset: usize,
    /// Size of one occurrence, in bytes.
    pub size: usize,
    /// Size of all occurrences, in bytes: `size` times the maximum count.
    pub extent: usize,
    /// Repetition, if the field has an `OCCURS` clause.
    pub occurs: Option<Occurs>,
    /// The field whose storage this one redefines.
    pub redefines: Option<FieldId>,
    /// The enclosing group, or `None` for a top-level field.
    pub parent: Option<FieldId>,
    /// Subordinate fields in source order.
    pub children: Vec<FieldId>,
}

/// Failure to find a field by name.
/// Ambiguity is reported rather than resolved by position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookupError {
    /// No field matches the qualified name.
    NotFound,
    /// More than one field matches; add qualifiers.
    Ambiguous,
}

impl fmt::Display for LookupError {
    /// Writes a single-line description of the lookup failure.
    /// The searched name is not repeated, so the output is safe to log.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotFound => "no field matches the qualified name",
            Self::Ambiguous => "more than one field matches the qualified name",
        })
    }
}

impl Error for LookupError {}

/// A resolved copybook: every field with its type, offset and size.
/// Several top-level records may share one copybook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// Every field, in source order.
    fields: Vec<Field>,
    /// Top-level fields, in source order.
    roots: Vec<FieldId>,
}

impl Layout {
    /// Returns every field in source order.
    /// `FieldId::index` gives a field's position in this slice.
    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Iterates over every field with its identifier, in source order.
    /// Parents are always visited before their children.
    pub fn iter(&self) -> impl Iterator<Item = (FieldId, &Field)> {
        self.fields
            .iter()
            .enumerate()
            .map(|(index, field)| (FieldId(index), field))
    }

    /// Returns the top-level fields in source order.
    /// Each one's `extent` is the length of its record.
    #[must_use]
    pub fn roots(&self) -> &[FieldId] {
        &self.roots
    }

    /// Returns the field with the given identifier.
    /// Returns `None` for an identifier from another layout.
    #[must_use]
    pub fn field(&self, id: FieldId) -> Option<&Field> {
        self.fields.get(id.0)
    }

    /// Returns the dotted path from the top-level field down to `id`.
    /// Unnamed fields appear as `FILLER`; the walk is bounded by the nesting depth.
    #[must_use]
    pub fn qualified_name(&self, id: FieldId) -> Option<String> {
        let mut names = Vec::new();
        let mut current = Some(id);
        while let Some(field) = current.and_then(|step| self.field(step)) {
            names.push(field.name.as_deref().unwrap_or("FILLER"));
            current = field.parent;
        }
        if names.is_empty() {
            return None;
        }
        names.reverse();
        Some(names.join("."))
    }

    /// Finds the single field named by a dotted path such as `BILL-DETAIL.TAX-AMOUNT`.
    /// Leading segments qualify by ancestor and may skip levels, as COBOL `OF` does.
    pub fn find(&self, path: &str) -> Result<FieldId, LookupError> {
        let segments: Vec<&str> = path.split('.').collect();
        let (last, qualifiers) = segments.split_last().ok_or(LookupError::NotFound)?;
        let mut found = None;
        for (index, field) in self.fields.iter().enumerate() {
            let named = field
                .name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(last));
            if named && self.ancestors_match(field.parent, qualifiers) {
                if found.is_some() {
                    return Err(LookupError::Ambiguous);
                }
                found = Some(FieldId(index));
            }
        }
        found.ok_or(LookupError::NotFound)
    }

    /// Reports whether `qualifiers`, innermost last, appear in order among the ancestors.
    /// Bounded by the nesting depth; ancestors that match no qualifier are skipped.
    fn ancestors_match(&self, start: Option<FieldId>, qualifiers: &[&str]) -> bool {
        let mut pending = qualifiers.iter().rev().peekable();
        let mut current = start;
        while let Some(field) = current.and_then(|step| self.field(step)) {
            let Some(wanted) = pending.peek() else { break };
            if field
                .name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(wanted))
            {
                pending.next();
            }
            current = field.parent;
        }
        pending.peek().is_none()
    }
}

/// Parses copybook source into a resolved layout.
/// Fails with a line-numbered error on anything it cannot lay out exactly.
pub fn parse(source: &str, format: SourceFormat) -> Result<Layout, ParseError> {
    let entries = parse_entries(&tokenize(source, format)?)?;
    let mut builder = Builder::default();
    for entry in &entries {
        builder.add(entry)?;
    }
    let Builder {
        mut fields, roots, ..
    } = builder;
    resolve_kinds(&mut fields, &entries)?;
    resolve_sizes(&mut fields)?;
    resolve_offsets(&mut fields, &roots)?;
    Ok(Layout { fields, roots })
}

/// Error for a broken internal invariant, at the given line.
/// Returned instead of panicking; it indicates a defect in this crate.
const fn internal(line: u32) -> ParseError {
    ParseError::new(line, ParseErrorKind::Internal)
}

/// Incremental tree builder driven by level numbers.
/// The stack holds the chain of open groups from the record down to the latest entry.
#[derive(Debug, Default)]
struct Builder {
    /// Fields added so far, in source order.
    fields: Vec<Field>,
    /// Top-level fields.
    roots: Vec<FieldId>,
    /// Open groups, outermost first.
    stack: Vec<FieldId>,
    /// For each field, its latest child that does not redefine another.
    last_base: Vec<Option<FieldId>>,
    /// The latest top-level field that does not redefine another.
    root_base: Option<FieldId>,
    /// Whether a level 01 or 77 entry has been seen.
    record_started: bool,
}

impl Builder {
    /// Adds one entry under the group its level number selects.
    /// Fails on inconsistent levels, misplaced `OCCURS` and invalid `REDEFINES`.
    fn add(&mut self, entry: &Entry) -> Result<(), ParseError> {
        let parent = self.parent_for(entry)?;
        let is_record = entry.level == RECORD_LEVEL || entry.level == STANDALONE_LEVEL;
        if is_record && entry.occurs.is_some() {
            return Err(ParseError::new(entry.line, ParseErrorKind::InvalidOccurs));
        }
        let base = match parent {
            Some(group) => self.last_base.get(group.0).copied().flatten(),
            None => self.root_base,
        };
        let redefines = self.resolve_redefines(entry, base)?;
        let id = FieldId(self.fields.len());
        self.fields.push(new_field(entry, parent, redefines));
        self.last_base.push(None);
        if let Some(group) = parent {
            let group_field = self.fields.get_mut(group.0).ok_or(internal(entry.line))?;
            group_field.children.push(id);
            if redefines.is_none() {
                let slot = self
                    .last_base
                    .get_mut(group.0)
                    .ok_or(internal(entry.line))?;
                *slot = Some(id);
            }
        } else {
            self.roots.push(id);
            if redefines.is_none() {
                self.root_base = Some(id);
            }
        }
        if entry.level != STANDALONE_LEVEL {
            self.stack.push(id);
        }
        Ok(())
    }

    /// Finds the enclosing group for `entry`, closing groups at the same or deeper level.
    /// Siblings must share a level number; a lower level after a record start is an error.
    fn parent_for(&mut self, entry: &Entry) -> Result<Option<FieldId>, ParseError> {
        let inconsistent = ParseError::new(entry.line, ParseErrorKind::InconsistentLevel);
        if entry.level == RECORD_LEVEL || entry.level == STANDALONE_LEVEL {
            self.stack.clear();
            self.record_started = true;
            return Ok(None);
        }
        while let Some(&top) = self.stack.last() {
            let top_level = self.fields.get(top.0).ok_or(internal(entry.line))?.level;
            if top_level < entry.level {
                break;
            }
            self.stack.pop();
        }
        let parent = self.stack.last().copied();
        let siblings = match parent {
            Some(group) => {
                &self
                    .fields
                    .get(group.0)
                    .ok_or(internal(entry.line))?
                    .children
            }
            None if self.record_started => return Err(inconsistent),
            None => &self.roots,
        };
        let sibling_level = siblings.first().and_then(|first| self.fields.get(first.0));
        if sibling_level.is_some_and(|sibling| sibling.level != entry.level) {
            return Err(inconsistent);
        }
        Ok(parent)
    }

    /// Resolves a `REDEFINES` target to the preceding sibling area.
    /// The target must be the latest sibling that does not itself redefine another.
    fn resolve_redefines(
        &self,
        entry: &Entry,
        base: Option<FieldId>,
    ) -> Result<Option<FieldId>, ParseError> {
        let Some(target_name) = entry.redefines.as_deref() else {
            return Ok(None);
        };
        let invalid = ParseError::new(entry.line, ParseErrorKind::InvalidRedefines);
        let target = base.ok_or(invalid)?;
        let field = self.fields.get(target.0).ok_or(internal(entry.line))?;
        if field.name.as_deref() == Some(target_name) && field.level == entry.level {
            Ok(Some(target))
        } else {
            Err(invalid)
        }
    }
}

/// Creates a field for `entry` with its type and geometry still unresolved.
/// Later passes fill in the kind, sizes and offset.
fn new_field(entry: &Entry, parent: Option<FieldId>, redefines: Option<FieldId>) -> Field {
    Field {
        name: entry.name.clone(),
        level: entry.level,
        line: entry.line,
        kind: FieldKind::Group,
        offset: 0,
        size: 0,
        extent: 0,
        occurs: entry.occurs.clone(),
        redefines,
        parent,
        children: Vec::new(),
    }
}

/// Assigns each field its group or elementary type, applying inherited usage.
/// Runs in source order, so a group's usage is known before its children are typed.
fn resolve_kinds(fields: &mut [Field], entries: &[Entry]) -> Result<(), ParseError> {
    let mut effective: Vec<Option<Usage>> = Vec::with_capacity(fields.len());
    for (field, entry) in fields.iter_mut().zip(entries) {
        let inherited = field
            .parent
            .and_then(|group| effective.get(group.0).copied().flatten());
        let usage = entry.usage.or(inherited);
        effective.push(usage);
        let at = |kind| ParseError::new(entry.line, kind);
        if field.children.is_empty() {
            let elementary =
                resolve_elementary(entry.picture, usage.unwrap_or(Usage::Display), entry.sign);
            field.kind = FieldKind::Elementary(elementary.map_err(at)?);
        } else if entry.picture.is_some() || entry.sign.is_some() {
            return Err(at(ParseErrorKind::UsageConflict));
        }
    }
    Ok(())
}

/// Combines picture, usage and sign clause into an elementary type.
/// Fails on combinations that are invalid COBOL or that cannot be laid out exactly.
fn resolve_elementary(
    picture: Option<Picture>,
    usage: Usage,
    sign: Option<SignPosition>,
) -> Result<Elementary, ParseErrorKind> {
    let picture = match (usage, picture) {
        (Usage::Float32, None) => return Ok(Elementary::Float32),
        (Usage::Float64, None) => return Ok(Elementary::Float64),
        (Usage::Float32 | Usage::Float64, Some(_)) => return Err(ParseErrorKind::UsageConflict),
        (_, None) => return Err(ParseErrorKind::MissingPicture),
        (_, Some(picture)) => picture,
    };
    if let Picture::Numeric {
        digits,
        scale,
        signed,
    } = picture
    {
        return resolve_numeric(digits, scale, signed, usage, sign);
    }
    if sign.is_some() {
        return Err(ParseErrorKind::UsageConflict);
    }
    match (usage, picture) {
        (Usage::Display | Usage::National, Picture::National { length }) => {
            Ok(Elementary::National { length })
        }
        (Usage::Display, Picture::Alphanumeric { length }) => {
            Ok(Elementary::Alphanumeric { length })
        }
        (Usage::Display, Picture::Alphabetic { length }) => Ok(Elementary::Alphabetic { length }),
        (Usage::Display, Picture::Edited { length }) => Ok(Elementary::Edited { length }),
        _ => Err(ParseErrorKind::UsageConflict),
    }
}

/// Resolves a numeric picture under a usage and optional sign clause.
/// A sign clause needs a signed display item; binary items hold at most 18 digits.
fn resolve_numeric(
    digits: u32,
    scale: u32,
    signed: bool,
    usage: Usage,
    sign: Option<SignPosition>,
) -> Result<Elementary, ParseErrorKind> {
    if sign.is_some() && (!signed || usage != Usage::Display) {
        return Err(ParseErrorKind::UsageConflict);
    }
    let storage = match usage {
        Usage::Display => NumericStorage::Zoned(sign.unwrap_or(SignPosition::TrailingEmbedded)),
        Usage::Packed => NumericStorage::Packed,
        Usage::Binary => NumericStorage::Binary,
        Usage::NativeBinary => NumericStorage::NativeBinary,
        Usage::National => return Err(ParseErrorKind::UnsupportedClause),
        Usage::Float32 | Usage::Float64 => return Err(ParseErrorKind::UsageConflict),
    };
    let binary = matches!(
        storage,
        NumericStorage::Binary | NumericStorage::NativeBinary
    );
    if binary && digits > MAX_BINARY_DIGITS {
        return Err(ParseErrorKind::DigitsOutOfRange);
    }
    Ok(Elementary::Numeric {
        digits,
        scale,
        signed,
        storage,
    })
}

/// Returns the storage size of an elementary item, in bytes.
/// Fails only if the size does not fit `usize`, which cannot happen on 32-bit or wider targets.
fn elementary_bytes(elementary: Elementary) -> Result<usize, ParseErrorKind> {
    let to_bytes = |count: u32| usize::try_from(count).map_err(|_| ParseErrorKind::RecordTooLarge);
    match elementary {
        Elementary::Alphanumeric { length }
        | Elementary::Alphabetic { length }
        | Elementary::Edited { length } => to_bytes(length),
        Elementary::National { length } => to_bytes(length)?
            .checked_mul(2)
            .ok_or(ParseErrorKind::RecordTooLarge),
        Elementary::Float32 => Ok(4),
        Elementary::Float64 => Ok(8),
        Elementary::Numeric {
            digits, storage, ..
        } => numeric_bytes(digits, storage),
    }
}

/// Returns the storage size of a numeric item with `digits` digits, in bytes.
/// Packed holds two digits per byte plus a sign nibble; binary is two, four or eight bytes.
fn numeric_bytes(digits: u32, storage: NumericStorage) -> Result<usize, ParseErrorKind> {
    let digits = usize::try_from(digits).map_err(|_| ParseErrorKind::RecordTooLarge)?;
    match storage {
        NumericStorage::Zoned(sign) => Ok(digits.saturating_add(usize::from(sign.is_separate()))),
        NumericStorage::Packed => Ok((digits / 2).saturating_add(1)),
        NumericStorage::Binary | NumericStorage::NativeBinary => match digits {
            1..=4 => Ok(2),
            5..=9 => Ok(4),
            10..=18 => Ok(8),
            _ => Err(ParseErrorKind::DigitsOutOfRange),
        },
    }
}

/// Adds `extra` to `total`, failing past `MAX_RECORD_BYTES`.
/// All record geometry goes through this so no size can exceed the limit.
fn bounded_add(total: usize, extra: usize) -> Result<usize, ParseErrorKind> {
    total
        .checked_add(extra)
        .filter(|&sum| sum <= MAX_RECORD_BYTES)
        .ok_or(ParseErrorKind::RecordTooLarge)
}

/// Computes each field's size and extent, children before parents.
/// Reverse source order visits every child before its group, so no recursion is needed.
fn resolve_sizes(fields: &mut [Field]) -> Result<(), ParseError> {
    for index in (0..fields.len()).rev() {
        let field = fields.get(index).ok_or(internal(0))?;
        let line = field.line;
        let at = |kind| ParseError::new(line, kind);
        let size = match field.kind {
            FieldKind::Elementary(elementary) => elementary_bytes(elementary).map_err(at)?,
            FieldKind::Group => group_size(fields, &field.children).map_err(at)?,
        };
        let count = field.occurs.as_ref().map_or(1, |occurs| occurs.max);
        let count = usize::try_from(count).map_err(|_| at(ParseErrorKind::RecordTooLarge))?;
        let extent = size
            .checked_mul(count)
            .filter(|&total| total <= MAX_RECORD_BYTES)
            .ok_or(at(ParseErrorKind::RecordTooLarge))?;
        let field = fields.get_mut(index).ok_or(internal(line))?;
        field.size = size;
        field.extent = extent;
    }
    Ok(())
}

/// Lays out `children` one after another and returns the start of each, relative to the group.
/// A redefining child starts where its target starts; the group ends at the furthest byte.
fn place_children(
    fields: &[Field],
    children: &[FieldId],
) -> Result<(Vec<usize>, usize), ParseErrorKind> {
    let mut starts = Vec::with_capacity(children.len());
    let (mut area_start, mut cursor) = (0_usize, 0_usize);
    for child in children {
        let field = fields.get(child.0).ok_or(ParseErrorKind::Internal)?;
        if field.redefines.is_none() {
            area_start = cursor;
        }
        cursor = cursor.max(bounded_add(area_start, field.extent)?);
        starts.push(area_start);
    }
    Ok((starts, cursor))
}

/// Returns the size of one occurrence of a group.
/// Every group has a child by construction; an empty one is an internal defect.
fn group_size(fields: &[Field], children: &[FieldId]) -> Result<usize, ParseErrorKind> {
    if children.is_empty() {
        return Err(ParseErrorKind::Internal);
    }
    place_children(fields, children).map(|(_, size)| size)
}

/// Assigns absolute offsets, parents before children.
/// Source order visits every group before its children, so no recursion is needed.
fn resolve_offsets(fields: &mut [Field], roots: &[FieldId]) -> Result<(), ParseError> {
    check_redefines_sizes(fields, roots)?;
    place_fragment_roots(fields, roots)?;
    for index in 0..fields.len() {
        let field = fields.get(index).ok_or(internal(0))?;
        let (line, base, children) = (field.line, field.offset, field.children.clone());
        check_redefines_sizes(fields, &children)?;
        place_at(fields, &children, base, line)?;
    }
    Ok(())
}

/// Lays out top-level items of a fragment that starts below level 01.
/// They are siblings under a record the including program declares, so they sit end to end.
fn place_fragment_roots(fields: &mut [Field], roots: &[FieldId]) -> Result<(), ParseError> {
    let first = roots.first().and_then(|root| fields.get(root.0));
    let Some((level, line)) = first.map(|field| (field.level, field.line)) else {
        return Ok(());
    };
    if level == RECORD_LEVEL || level == STANDALONE_LEVEL {
        return Ok(());
    }
    place_at(fields, roots, 0, line)
}

/// Sets the offset of each of `siblings`, laid out from absolute offset `base`.
/// Redefining siblings share the offset of the area they redefine.
fn place_at(
    fields: &mut [Field],
    siblings: &[FieldId],
    base: usize,
    line: u32,
) -> Result<(), ParseError> {
    let at = |kind| ParseError::new(line, kind);
    let (starts, _) = place_children(fields, siblings).map_err(at)?;
    for (sibling, start) in siblings.iter().zip(starts) {
        let offset = bounded_add(base, start).map_err(at)?;
        fields.get_mut(sibling.0).ok_or(internal(line))?.offset = offset;
    }
    Ok(())
}

/// Rejects a redefinition larger than its target, except at level 01.
/// A larger redefinition below level 01 would overlap the following sibling.
fn check_redefines_sizes(fields: &[Field], siblings: &[FieldId]) -> Result<(), ParseError> {
    for sibling in siblings {
        let field = fields.get(sibling.0).ok_or(internal(0))?;
        let Some(target) = field.redefines else {
            continue;
        };
        let target_extent = fields.get(target.0).ok_or(internal(field.line))?.extent;
        if field.level != RECORD_LEVEL && field.extent > target_extent {
            return Err(ParseError::new(
                field.line,
                ParseErrorKind::InvalidRedefines,
            ));
        }
    }
    Ok(())
}
