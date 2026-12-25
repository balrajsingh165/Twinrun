//! Loads a copybook and builds the decoding plan from command-line options.
//! Shared by every command that reads record files.

use std::fs;

use twinrun_codec::{ByteOrder, CodePage};
use twinrun_copybook::{FieldId, Layout, SourceFormat, parse};
use twinrun_record::{Options, Plan, Scope};

use crate::args::Parsed;
use crate::error::{CliError, environment, input};

/// Level numbers that start a record rather than a fragment item.
/// Mirrors the copybook rules for levels 01 and 77.
const RECORD_LEVELS: [u8; 2] = [1, 77];

/// A loaded copybook with its compiled plan and the scope it covers.
/// Everything a command needs to read and name record fields.
#[derive(Debug)]
pub(crate) struct Setup {
    /// The resolved copybook.
    pub(crate) layout: Layout,
    /// The decoding plan for the chosen record.
    pub(crate) plan: Plan,
    /// The chosen record, or `None` for a fragment.
    pub(crate) record: Option<FieldId>,
}

/// Reads and parses the copybook named by `--copybook`.
/// `--source-format` selects fixed (the default) or free format.
pub(crate) fn load_layout(parsed: &Parsed) -> Result<Layout, CliError> {
    let path = parsed.require("copybook")?;
    let format = match parsed.get("source-format").unwrap_or("fixed") {
        "fixed" => SourceFormat::Fixed,
        "free" => SourceFormat::Free,
        other => {
            return Err(CliError::Usage(format!(
                "--source-format must be fixed or free, not {other}"
            )));
        }
    };
    let source = fs::read_to_string(path)
        .map_err(|error| environment(&format!("cannot read copybook {path}"), error))?;
    parse(&source, format).map_err(|error| input(&format!("copybook {path}"), error))
}

/// Loads the copybook and compiles a plan from `--codepage`, `--byte-order` and `--select`.
/// Code page and byte order are required, because guessing them would change values.
pub(crate) fn load(parsed: &Parsed) -> Result<Setup, CliError> {
    let layout = load_layout(parsed)?;
    let code_page = code_page(parsed.require("codepage")?)?;
    let byte_order = match parsed.require("byte-order")? {
        "big" => ByteOrder::BigEndian,
        "little" => ByteOrder::LittleEndian,
        other => {
            return Err(CliError::Usage(format!(
                "--byte-order must be big or little, not {other}"
            )));
        }
    };
    let record = choose_record(&layout, parsed.get("record"))?;
    let mut options = Options::new(code_page, byte_order);
    for name in parsed.all("select") {
        options.selected.push(find(&layout, name)?);
    }
    let scope = record.map_or(Scope::Fragment, Scope::Record);
    let plan = Plan::new(&layout, scope, &options)
        .map_err(|error| input("cannot build a decoding plan", error))?;
    Ok(Setup {
        layout,
        plan,
        record,
    })
}

/// Maps a code page name such as `CP037` to its code page.
/// Names are case-insensitive; unknown names list the supported ones.
pub(crate) fn code_page(name: &str) -> Result<CodePage, CliError> {
    CodePage::ALL
        .into_iter()
        .find(|page| page.name().eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            let known: Vec<&str> = CodePage::ALL.iter().map(|page| page.name()).collect();
            CliError::Usage(format!(
                "unknown code page {name}; use one of {}",
                known.join(", ")
            ))
        })
}

/// Finds a field by its dotted name.
/// Fails with a usage error when the name matches no field or several.
pub(crate) fn find(layout: &Layout, name: &str) -> Result<FieldId, CliError> {
    layout
        .find(name)
        .map_err(|error| CliError::Usage(format!("field {name}: {error}")))
}

/// Chooses the record to decode: the named one, the only one, or the whole fragment.
/// A copybook with several records needs `--record`.
fn choose_record(layout: &Layout, name: Option<&str>) -> Result<Option<FieldId>, CliError> {
    if let Some(name) = name {
        let id = find(layout, name)?;
        return if layout.roots().contains(&id) {
            Ok(Some(id))
        } else {
            Err(CliError::Usage(format!(
                "--record {name} is not a top-level record"
            )))
        };
    }
    let records: Vec<FieldId> = layout
        .roots()
        .iter()
        .copied()
        .filter(|root| {
            layout
                .field(*root)
                .is_some_and(|field| RECORD_LEVELS.contains(&field.level))
        })
        .collect();
    match records.as_slice() {
        [] => Ok(None),
        [only] => Ok(Some(*only)),
        _ => Err(CliError::Usage(
            "the copybook holds several records; choose one with --record".to_owned(),
        )),
    }
}

impl Setup {
    /// Returns the display name of a slot: its field path without the record name, with occurrences.
    /// Occurrence numbers are one-based, as COBOL subscripts are.
    #[must_use]
    pub(crate) fn slot_name(&self, slot: usize) -> String {
        let Some(slot) = self.plan.slots().get(slot) else {
            return "?".to_owned();
        };
        let full = self.layout.qualified_name(slot.field).unwrap_or_default();
        let record_name = self
            .record
            .and_then(|id| self.layout.field(id))
            .and_then(|field| field.name.clone());
        let name = match record_name {
            Some(record) => full
                .strip_prefix(&format!("{record}."))
                .map_or(full.clone(), str::to_owned),
            None => full,
        };
        if slot.occurrence.is_empty() {
            return name;
        }
        let subscripts: Vec<String> = slot
            .occurrence
            .iter()
            .map(|index| index.saturating_add(1).to_string())
            .collect();
        format!("{name}({})", subscripts.join(","))
    }

    /// Returns the slots of `name` and of every field inside it.
    /// Fails when the field decodes to no slot, such as an excluded redefinition.
    pub(crate) fn slots_within(&self, name: &str) -> Result<Vec<usize>, CliError> {
        let target = find(&self.layout, name)?;
        let slots: Vec<usize> = self
            .plan
            .slots()
            .iter()
            .enumerate()
            .filter(|(_, slot)| self.is_within(slot.field, target))
            .map(|(index, _)| index)
            .collect();
        if slots.is_empty() {
            return Err(CliError::Usage(format!(
                "field {name} is not decoded in this record"
            )));
        }
        Ok(slots)
    }

    /// Reports whether `field` is `ancestor` or lies inside it.
    /// Bounded by the nesting depth of the copybook.
    fn is_within(&self, field: FieldId, ancestor: FieldId) -> bool {
        let mut current = Some(field);
        while let Some(step) = current {
            if step == ancestor {
                return true;
            }
            current = self.layout.field(step).and_then(|node| node.parent);
        }
        false
    }
}
