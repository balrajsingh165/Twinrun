//! Compiles a layout into a flat decoding plan: one slot per elementary field occurrence.
//! All structure is resolved once, so decoding a record is a single pass over the slots.

use twinrun_codec::{ByteOrder, CodePage, Signedness, ZonedSign};
use twinrun_copybook::{
    Elementary, Field, FieldId, FieldKind, Layout, NumericStorage, SignPosition,
};

use crate::error::{PlanError, PlanErrorKind};

/// Largest number of slots one plan may hold.
/// Bounds memory for layouts whose tables expand to many occurrences.
pub const MAX_SLOTS: usize = 1_048_576;

/// Level number of a record description entry.
/// Top-level fields at this level or 77 are records, not fragment items.
const RECORD_LEVEL: u8 = 1;

/// Level number of an independent elementary item.
/// Treated as a record of its own.
const STANDALONE_LEVEL: u8 = 77;

/// How the bytes of one slot are turned into a value.
/// Every variant maps to one decoder in `twinrun-codec`, except `Unparsed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decoder {
    /// Text in the plan's code page.
    Text,
    /// Zoned decimal with the given scale and sign position.
    Zoned {
        /// Implied fractional digits.
        scale: u8,
        /// Where the sign is stored.
        sign: ZonedSign,
    },
    /// Packed decimal with the given scale.
    Packed {
        /// Implied fractional digits.
        scale: u8,
    },
    /// Binary integer with the given scale and signedness, in the plan's byte order.
    Binary {
        /// Implied fractional digits.
        scale: u8,
        /// Whether the picture is signed.
        signedness: Signedness,
    },
    /// Not decoded: national text and floating point. Counted as unparsed.
    Unparsed,
}

/// Presence condition for an occurrence of an `OCCURS DEPENDING ON` table.
/// The occurrence exists when its index is below the count held by the controlling slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Guard {
    /// Index of the slot holding the count; always earlier than the guarded slot.
    pub(crate) controller: usize,
    /// Zero-based occurrence index of the guarded slot within the table.
    pub(crate) index: u32,
    /// Smallest valid count.
    pub(crate) min: u32,
    /// Largest valid count.
    pub(crate) max: u32,
}

/// One elementary field occurrence at a fixed position in the record.
/// Slots are grouped by field in source order; a field's occurrences follow in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// The elementary field this slot decodes.
    pub field: FieldId,
    /// Zero-based occurrence indices, outermost table first; empty outside tables.
    pub occurrence: Vec<u32>,
    /// Byte offset from the start of the record.
    pub offset: usize,
    /// Size in bytes.
    pub size: usize,
    /// How the bytes are decoded.
    pub decoder: Decoder,
    /// Presence condition when the slot is inside a `DEPENDING ON` table.
    pub(crate) guard: Option<Guard>,
}

impl Slot {
    /// Reports whether the slot is inside an `OCCURS DEPENDING ON` table.
    /// Such a slot may be absent from a given record.
    #[must_use]
    pub const fn is_conditional(&self) -> bool {
        self.guard.is_some()
    }
}

/// Which part of a layout a plan decodes.
/// A copybook may hold several records, or items included under a record elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The top-level record with this identifier.
    Record(FieldId),
    /// All top-level items of a copybook that starts below level 01, laid end to end.
    Fragment,
}

/// Settings that the layout cannot supply and that must never be guessed.
/// Code page and byte order are properties of the system that wrote the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Code page of text fields.
    pub code_page: CodePage,
    /// Byte order of binary fields.
    pub byte_order: ByteOrder,
    /// Redefining fields to decode in place of the areas they redefine.
    pub selected: Vec<FieldId>,
}

impl Options {
    /// Builds options with no redefinitions selected.
    /// Each redefined area is then decoded with its original definition.
    #[must_use]
    pub const fn new(code_page: CodePage, byte_order: ByteOrder) -> Self {
        Self {
            code_page,
            byte_order,
            selected: Vec::new(),
        }
    }
}

/// How many bytes of a record each kind of slot covers, counting every possible occurrence.
/// Unparsed and uncovered bytes are not semantically verified and count against coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ByteCoverage {
    /// Bytes decoded as text or numbers.
    pub semantic: usize,
    /// Bytes compared only as bytes: national text and floating point.
    pub unparsed: usize,
    /// Bytes no decoded slot covers, such as the tail of a shorter selected redefinition.
    pub uncovered: usize,
}

/// A compiled decoding plan for one record layout.
/// Build it once per layout and reuse it for every record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Every slot, in decoding order.
    pub(crate) slots: Vec<Slot>,
    /// Record length in bytes.
    pub(crate) record_length: usize,
    /// Code page of text fields.
    pub(crate) code_page: CodePage,
    /// Byte order of binary fields.
    pub(crate) byte_order: ByteOrder,
    /// Byte coverage of the slots.
    pub(crate) coverage: ByteCoverage,
}

impl Plan {
    /// Compiles `layout` for the records in `scope` using `options`.
    /// Fails on an invalid scope or selection, or an unsupported `DEPENDING ON` arrangement.
    pub fn new(layout: &Layout, scope: Scope, options: &Options) -> Result<Self, PlanError> {
        let roots = scope_roots(layout, scope)?;
        let included = included_fields(layout, &roots, &options.selected)?;
        let record_length = roots
            .iter()
            .filter_map(|root| layout.field(*root))
            .map(|field| field.offset.saturating_add(field.extent))
            .max()
            .unwrap_or(0);
        let slots = build_slots(layout, &included)?;
        let coverage = measure(&slots, record_length)?;
        Ok(Self {
            slots,
            record_length,
            code_page: options.code_page,
            byte_order: options.byte_order,
            coverage,
        })
    }

    /// Returns every slot in decoding order.
    /// A decoded record holds one cell per slot, in the same order.
    #[must_use]
    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    /// Returns the record length in bytes.
    /// Every record given to the plan must be exactly this long.
    #[must_use]
    pub const fn record_length(&self) -> usize {
        self.record_length
    }

    /// Returns how many bytes are decoded, unparsed and uncovered.
    /// Used to report what share of a record is semantically verified.
    #[must_use]
    pub const fn coverage(&self) -> ByteCoverage {
        self.coverage
    }
}

/// Returns the top-level fields that `scope` covers.
/// A fragment scope is valid only when no top-level field is a record.
fn scope_roots(layout: &Layout, scope: Scope) -> Result<Vec<FieldId>, PlanError> {
    match scope {
        Scope::Record(id) if layout.roots().contains(&id) => Ok(vec![id]),
        Scope::Record(id) if layout.field(id).is_some() => {
            Err(PlanError::new(Some(id), PlanErrorKind::NotARecord))
        }
        Scope::Record(id) => Err(PlanError::new(Some(id), PlanErrorKind::UnknownField)),
        Scope::Fragment => {
            let is_record = |id: &FieldId| {
                layout.field(*id).is_some_and(|field| {
                    field.level == RECORD_LEVEL || field.level == STANDALONE_LEVEL
                })
            };
            if layout.roots().iter().any(is_record) {
                Err(PlanError::new(None, PlanErrorKind::AmbiguousRecord))
            } else {
                Ok(layout.roots().to_vec())
            }
        }
    }
}

/// Decides which fields are decoded, resolving each `REDEFINES` area to one definition.
/// Source order visits parents first, so one forward pass suffices.
fn included_fields(
    layout: &Layout,
    roots: &[FieldId],
    selected: &[FieldId],
) -> Result<Vec<bool>, PlanError> {
    let count = layout.fields().len();
    let mut chosen = vec![false; count];
    let mut replaced = vec![false; count];
    for &id in selected {
        let target = layout
            .field(id)
            .ok_or(PlanError::new(Some(id), PlanErrorKind::UnknownField))?
            .redefines
            .ok_or(PlanError::new(Some(id), PlanErrorKind::InvalidSelection))?;
        let slot = replaced
            .get_mut(target.index())
            .ok_or(PlanError::new(Some(id), PlanErrorKind::Internal))?;
        if *slot {
            return Err(PlanError::new(
                Some(id),
                PlanErrorKind::ConflictingSelection,
            ));
        }
        *slot = true;
        *chosen
            .get_mut(id.index())
            .ok_or(PlanError::new(Some(id), PlanErrorKind::Internal))? = true;
    }
    let mut included = vec![false; count];
    for (index, field) in layout.fields().iter().enumerate() {
        let in_scope = match field.parent {
            Some(parent) => included.get(parent.index()).copied().unwrap_or(false),
            None => roots.iter().any(|root| root.index() == index),
        };
        let picked = match field.redefines {
            Some(_) => chosen.get(index).copied().unwrap_or(false),
            None => !replaced.get(index).copied().unwrap_or(false),
        };
        *included
            .get_mut(index)
            .ok_or(PlanError::new(None, PlanErrorKind::Internal))? = in_scope && picked;
    }
    for &id in selected {
        if !included.get(id.index()).copied().unwrap_or(false) {
            return Err(PlanError::new(Some(id), PlanErrorKind::InvalidSelection));
        }
    }
    Ok(included)
}

/// One table dimension enclosing an elementary field.
/// Collected innermost first while walking up the tree.
#[derive(Debug, Clone, Copy)]
struct Dimension {
    /// Size of one occurrence of the table, in bytes.
    stride: usize,
    /// Maximum number of occurrences.
    count: u32,
    /// The table field, when it has `DEPENDING ON`.
    depending: Option<FieldId>,
}

/// Expands every included elementary field into its occurrence slots.
/// Controlling fields of `DEPENDING ON` tables are resolved to earlier slots.
fn build_slots(layout: &Layout, included: &[bool]) -> Result<Vec<Slot>, PlanError> {
    let mut slots = Vec::new();
    let mut first_slot: Vec<Option<usize>> = vec![None; layout.fields().len()];
    for (id, field) in layout.iter() {
        let FieldKind::Elementary(elementary) = field.kind else {
            continue;
        };
        if !included.get(id.index()).copied().unwrap_or(false) {
            continue;
        }
        let decoder = decoder_for(elementary).map_err(|kind| PlanError::new(Some(id), kind))?;
        let dimensions = dimensions_of(layout, id)?;
        let guard_source = depending_dimension(layout, &dimensions, &first_slot, id)?;
        if let Some(entry) = first_slot.get_mut(id.index()) {
            *entry = Some(slots.len());
        }
        expand(
            &mut slots,
            Target { id, field, decoder },
            &dimensions,
            guard_source,
        )?;
    }
    Ok(slots)
}

/// Collects the table dimensions enclosing field `id`, outermost first.
/// The walk follows parent links, so it is bounded by the nesting depth.
fn dimensions_of(layout: &Layout, id: FieldId) -> Result<Vec<Dimension>, PlanError> {
    let mut dimensions = Vec::new();
    let mut current = Some(id);
    while let Some(step) = current {
        let node = layout
            .field(step)
            .ok_or(PlanError::new(Some(step), PlanErrorKind::Internal))?;
        if let Some(occurs) = &node.occurs {
            let depending = occurs.depending_on.as_ref().map(|_| step);
            dimensions.push(Dimension {
                stride: node.size,
                count: occurs.max,
                depending,
            });
        }
        current = node.parent;
    }
    dimensions.reverse();
    Ok(dimensions)
}

/// Finds the single `DEPENDING ON` dimension and resolves its controlling slot.
/// Returns the dimension's position and the guard template, or `None` without one.
fn depending_dimension(
    layout: &Layout,
    dimensions: &[Dimension],
    first_slot: &[Option<usize>],
    field: FieldId,
) -> Result<Option<(usize, Guard)>, PlanError> {
    let mut found = dimensions
        .iter()
        .enumerate()
        .filter_map(|(position, dimension)| dimension.depending.map(|table| (position, table)));
    let Some((position, table)) = found.next() else {
        return Ok(None);
    };
    if found.next().is_some() {
        return Err(PlanError::new(
            Some(field),
            PlanErrorKind::NestedDependingOn,
        ));
    }
    let table_field = layout
        .field(table)
        .ok_or(PlanError::new(Some(table), PlanErrorKind::Internal))?;
    let occurs = table_field
        .occurs
        .as_ref()
        .ok_or(PlanError::new(Some(table), PlanErrorKind::Internal))?;
    let name = occurs
        .depending_on
        .as_deref()
        .ok_or(PlanError::new(Some(table), PlanErrorKind::Internal))?;
    let controller = layout
        .find(name)
        .map_err(|_| PlanError::new(Some(table), PlanErrorKind::DependingOnNotFound))?;
    let controller_slot = check_controller(layout, controller, table, first_slot)?;
    let guard = Guard {
        controller: controller_slot,
        index: 0,
        min: occurs.min,
        max: occurs.max,
    };
    Ok(Some((position, guard)))
}

/// Validates the controlling field of a `DEPENDING ON` table and returns its slot index.
/// It must be elementary numeric, outside any table, and decoded before the table.
fn check_controller(
    layout: &Layout,
    controller: FieldId,
    table: FieldId,
    first_slot: &[Option<usize>],
) -> Result<usize, PlanError> {
    let field = layout
        .field(controller)
        .ok_or(PlanError::new(Some(table), PlanErrorKind::Internal))?;
    if !matches!(
        field.kind,
        FieldKind::Elementary(Elementary::Numeric { .. })
    ) {
        return Err(PlanError::new(
            Some(controller),
            PlanErrorKind::DependingOnNotNumeric,
        ));
    }
    let mut ancestor = Some(field);
    while let Some(node) = ancestor {
        if node.occurs.is_some() {
            return Err(PlanError::new(
                Some(controller),
                PlanErrorKind::DependingOnInTable,
            ));
        }
        ancestor = node.parent.and_then(|parent| layout.field(parent));
    }
    first_slot
        .get(controller.index())
        .copied()
        .flatten()
        .ok_or(PlanError::new(
            Some(controller),
            PlanErrorKind::DependingOnAfterTable,
        ))
}

/// The elementary field being expanded into slots.
/// Groups the values every slot of the field shares.
#[derive(Debug, Clone, Copy)]
struct Target<'layout> {
    /// Identifier of the field.
    id: FieldId,
    /// The field itself.
    field: &'layout Field,
    /// Decoder shared by every occurrence.
    decoder: Decoder,
}

/// Appends one slot per occurrence of the target, enumerating indices like an odometer.
/// The number of occurrences is bounded by `MAX_SLOTS` before any slot is created.
fn expand(
    slots: &mut Vec<Slot>,
    target: Target<'_>,
    dimensions: &[Dimension],
    guard_source: Option<(usize, Guard)>,
) -> Result<(), PlanError> {
    let too_many = PlanError::new(Some(target.id), PlanErrorKind::TooManySlots);
    let total = dimensions.iter().try_fold(1_usize, |product, dimension| {
        product.checked_mul(usize::try_from(dimension.count).ok()?)
    });
    let total = total
        .filter(|&count| count <= MAX_SLOTS.saturating_sub(slots.len()))
        .ok_or(too_many)?;
    let mut indices = vec![0_u32; dimensions.len()];
    for _ in 0..total {
        let offset =
            occurrence_offset(target.field.offset, dimensions, &indices).ok_or(too_many)?;
        let guard = guard_source.and_then(|(position, template)| {
            indices
                .get(position)
                .map(|&index| Guard { index, ..template })
        });
        slots.push(Slot {
            field: target.id,
            occurrence: indices.clone(),
            offset,
            size: target.field.size,
            decoder: target.decoder,
            guard,
        });
        advance(&mut indices, dimensions);
    }
    Ok(())
}

/// Returns the absolute offset of the occurrence with the given indices.
/// Returns `None` on arithmetic overflow, which the record size limit rules out.
fn occurrence_offset(base: usize, dimensions: &[Dimension], indices: &[u32]) -> Option<usize> {
    dimensions
        .iter()
        .zip(indices)
        .try_fold(base, |offset, (dimension, &index)| {
            offset.checked_add(dimension.stride.checked_mul(usize::try_from(index).ok()?)?)
        })
}

/// Moves `indices` to the next occurrence in row-major order.
/// The innermost index changes fastest; bounded by the number of dimensions.
fn advance(indices: &mut [u32], dimensions: &[Dimension]) {
    for (index, dimension) in indices.iter_mut().zip(dimensions).rev() {
        let next = index.saturating_add(1);
        if next < dimension.count {
            *index = next;
            return;
        }
        *index = 0;
    }
}

/// Chooses the decoder for an elementary type.
/// Types without a decoder are marked unparsed rather than guessed at.
fn decoder_for(elementary: Elementary) -> Result<Decoder, PlanErrorKind> {
    let scale_of = |scale: u32| u8::try_from(scale).map_err(|_| PlanErrorKind::Internal);
    Ok(match elementary {
        Elementary::Alphanumeric { .. }
        | Elementary::Alphabetic { .. }
        | Elementary::Edited { .. } => Decoder::Text,
        Elementary::National { .. } | Elementary::Float32 | Elementary::Float64 => {
            Decoder::Unparsed
        }
        Elementary::Numeric {
            scale,
            signed,
            storage,
            ..
        } => {
            let scale = scale_of(scale)?;
            match storage {
                NumericStorage::Zoned(position) => Decoder::Zoned {
                    scale,
                    sign: zoned_sign(position),
                },
                NumericStorage::Packed => Decoder::Packed { scale },
                NumericStorage::Binary | NumericStorage::NativeBinary => {
                    let signedness = if signed {
                        Signedness::Signed
                    } else {
                        Signedness::Unsigned
                    };
                    Decoder::Binary { scale, signedness }
                }
            }
        }
    })
}

/// Maps a copybook sign position to the decoder's sign position.
/// The two enums describe the same four layouts.
const fn zoned_sign(position: SignPosition) -> ZonedSign {
    match position {
        SignPosition::TrailingEmbedded => ZonedSign::TrailingEmbedded,
        SignPosition::LeadingEmbedded => ZonedSign::LeadingEmbedded,
        SignPosition::TrailingSeparate => ZonedSign::TrailingSeparate,
        SignPosition::LeadingSeparate => ZonedSign::LeadingSeparate,
    }
}

/// Totals the bytes covered by semantic and unparsed slots.
/// Fails if a slot extends past the record, which would be an internal defect.
fn measure(slots: &[Slot], record_length: usize) -> Result<ByteCoverage, PlanError> {
    let mut coverage = ByteCoverage::default();
    for slot in slots {
        let end = slot.offset.checked_add(slot.size);
        if end.is_none_or(|end| end > record_length) {
            return Err(PlanError::new(Some(slot.field), PlanErrorKind::Internal));
        }
        let bucket = if slot.decoder == Decoder::Unparsed {
            &mut coverage.unparsed
        } else {
            &mut coverage.semantic
        };
        *bucket = bucket.saturating_add(slot.size);
    }
    let covered = coverage.semantic.saturating_add(coverage.unparsed);
    coverage.uncovered = record_length.saturating_sub(covered);
    Ok(coverage)
}
