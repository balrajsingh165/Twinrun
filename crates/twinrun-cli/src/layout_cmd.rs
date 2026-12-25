//! The `layout` command: prints every field of a copybook with its offset, size and type.
//! Lets a user check that a copybook is read as intended before comparing anything.

use std::io::{self, Write};

use twinrun_copybook::{Elementary, Field, FieldKind, Layout, NumericStorage, SignPosition};

use crate::args::Parsed;
use crate::error::{CliError, environment};
use crate::setup::load_layout;

/// Options the `layout` command accepts.
/// Anything else is reported as a usage error.
pub(crate) const OPTIONS: [&str; 2] = ["copybook", "source-format"];

/// Runs the `layout` command and writes the field table to `out`.
/// Fails without output when the copybook cannot be read or parsed.
pub(crate) fn run(parsed: &Parsed, out: &mut dyn Write) -> Result<(), CliError> {
    parsed.check_known(&OPTIONS)?;
    let layout = load_layout(parsed)?;
    write_table(&layout, out).map_err(|error| environment("cannot write output", error))
}

/// Writes one header per record and one row per field, in source order.
/// Indentation follows nesting depth so the hierarchy is visible.
fn write_table(layout: &Layout, out: &mut dyn Write) -> io::Result<()> {
    for &root in layout.roots() {
        if let Some(field) = layout.field(root) {
            writeln!(
                out,
                "{}  {} bytes",
                field.name.as_deref().unwrap_or("FILLER"),
                field.extent
            )?;
        }
    }
    writeln!(out)?;
    writeln!(
        out,
        "{:>7} {:>6} {:>7}  {:<5} {:<32} TYPE",
        "OFFSET", "SIZE", "OCCURS", "LEVEL", "FIELD"
    )?;
    for (_, field) in layout.iter() {
        let depth = depth(layout, field);
        let name = format!(
            "{}{}",
            "  ".repeat(depth),
            field.name.as_deref().unwrap_or("FILLER")
        );
        let occurs = field
            .occurs
            .as_ref()
            .map_or(String::new(), |occurs| occurs.max.to_string());
        writeln!(
            out,
            "{:>7} {:>6} {:>7}  {:<5} {:<32} {}",
            field.offset,
            field.size,
            occurs,
            format!("{:02}", field.level),
            name,
            type_text(field)
        )?;
    }
    Ok(())
}

/// Returns how many groups enclose `field`.
/// Bounded by the nesting depth of the copybook.
fn depth(layout: &Layout, field: &Field) -> usize {
    let mut count = 0_usize;
    let mut current = field.parent;
    while let Some(parent) = current {
        count = count.saturating_add(1);
        current = layout.field(parent).and_then(|node| node.parent);
    }
    count
}

/// Describes a field's type in COBOL terms.
/// Groups say `group`; elementary items show picture-like text and storage.
fn type_text(field: &Field) -> String {
    let FieldKind::Elementary(elementary) = field.kind else {
        return "group".to_owned();
    };
    match elementary {
        Elementary::Alphanumeric { length } => format!("text X({length})"),
        Elementary::Alphabetic { length } => format!("text A({length})"),
        Elementary::Edited { length } => format!("edited, {length} characters"),
        Elementary::National { length } => format!("national N({length}), not decoded"),
        Elementary::Float32 => "COMP-1 float, not decoded".to_owned(),
        Elementary::Float64 => "COMP-2 float, not decoded".to_owned(),
        Elementary::Numeric {
            digits,
            scale,
            signed,
            storage,
        } => {
            let sign = if signed { "S" } else { "" };
            let whole = digits.saturating_sub(scale);
            let point = if scale > 0 {
                format!("V9({scale})")
            } else {
                String::new()
            };
            format!("number {sign}9({whole}){point} {}", storage_text(storage))
        }
    }
}

/// Names a numeric storage format.
/// Matches the usage words of a copybook.
const fn storage_text(storage: NumericStorage) -> &'static str {
    match storage {
        NumericStorage::Zoned(SignPosition::TrailingEmbedded) => "DISPLAY",
        NumericStorage::Zoned(SignPosition::LeadingEmbedded) => "DISPLAY SIGN LEADING",
        NumericStorage::Zoned(SignPosition::TrailingSeparate) => "DISPLAY SIGN TRAILING SEPARATE",
        NumericStorage::Zoned(SignPosition::LeadingSeparate) => "DISPLAY SIGN LEADING SEPARATE",
        NumericStorage::Packed => "COMP-3",
        NumericStorage::Binary => "COMP",
        NumericStorage::NativeBinary => "COMP-5",
    }
}
