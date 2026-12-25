//! Parses command-line arguments into a command and its options, without any library.
//! Every option is named explicitly; unknown or repeated single options are errors.

use std::collections::BTreeMap;

use crate::error::CliError;

/// Options that may be given more than once.
/// Every other option may appear at most once.
const REPEATABLE: [&str; 3] = ["tolerance", "ignore", "select"];

/// Options that take no value.
/// Their presence alone switches them on.
const FLAGS: [&str; 1] = ["fail-on-limitations"];

/// A parsed command line: the command, its positional arguments and its options.
/// Options are kept in an ordered map so their handling never depends on hashing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Parsed {
    /// The command name, such as `compare`.
    pub(crate) command: String,
    /// Arguments that are not options, in order.
    pub(crate) positional: Vec<String>,
    /// Option values by name, without the leading dashes; flags have an empty value.
    pub(crate) options: BTreeMap<String, Vec<String>>,
}

impl Parsed {
    /// Returns the single value of an option, if given.
    /// Repeated single options are rejected while parsing, so there is at most one.
    #[must_use]
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.options
            .get(name)
            .and_then(|values| values.first())
            .map(String::as_str)
    }

    /// Returns the value of a required option.
    /// Fails with a usage error naming the missing option.
    pub(crate) fn require(&self, name: &str) -> Result<&str, CliError> {
        self.get(name)
            .ok_or_else(|| CliError::Usage(format!("missing required option --{name}")))
    }

    /// Returns every value of a repeatable option, in the order given.
    /// Returns an empty slice when the option is absent.
    #[must_use]
    pub(crate) fn all(&self, name: &str) -> &[String] {
        self.options.get(name).map_or(&[], Vec::as_slice)
    }

    /// Reports whether a flag was given.
    /// Flags carry no value.
    #[must_use]
    pub(crate) fn flag(&self, name: &str) -> bool {
        self.options.contains_key(name)
    }

    /// Fails if any option is not in `allowed`.
    /// Catches misspelled options instead of silently ignoring them.
    pub(crate) fn check_known(&self, allowed: &[&str]) -> Result<(), CliError> {
        match self
            .options
            .keys()
            .find(|name| !allowed.contains(&name.as_str()))
        {
            Some(name) => Err(CliError::Usage(format!(
                "unknown option --{name} for `{}`",
                self.command
            ))),
            None => Ok(()),
        }
    }
}

/// Parses arguments, excluding the program name.
/// Bounded by the argument count: every iteration consumes at least one argument.
pub(crate) fn parse(arguments: &[String]) -> Result<Parsed, CliError> {
    let mut parsed = Parsed::default();
    let mut rest = arguments.iter();
    parsed.command = rest.next().cloned().unwrap_or_else(|| "help".to_owned());
    while let Some(argument) = rest.next() {
        let Some(name) = argument.strip_prefix("--") else {
            parsed.positional.push(argument.clone());
            continue;
        };
        let (name, inline) = match name.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (name, None),
        };
        let value = if FLAGS.contains(&name) {
            String::new()
        } else {
            match inline {
                Some(value) => value,
                None => rest
                    .next()
                    .cloned()
                    .ok_or_else(|| CliError::Usage(format!("option --{name} needs a value")))?,
            }
        };
        let values = parsed.options.entry(name.to_owned()).or_default();
        if !values.is_empty() && !REPEATABLE.contains(&name) {
            return Err(CliError::Usage(format!(
                "option --{name} given more than once"
            )));
        }
        values.push(value);
    }
    Ok(parsed)
}

/// Unit tests for argument parsing.
/// Each test names the requirement it guards.
#[cfg(test)]
mod tests {
    use super::parse;
    use crate::error::CliError;

    /// Converts string literals into owned arguments.
    /// Keeps the test cases on one line.
    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    /// Guards INT-001: options, inline values, repeats, flags and positionals are parsed.
    /// No argument is lost or reordered.
    #[test]
    fn parses_every_form() {
        let parsed = parse(&args(&[
            "compare",
            "--key",
            "ID",
            "--ignore=TS",
            "--ignore",
            "NOTE",
            "--fail-on-limitations",
            "extra",
        ]))
        .expect("parses");
        assert_eq!(parsed.command, "compare");
        assert_eq!(parsed.get("key"), Some("ID"));
        assert_eq!(parsed.all("ignore"), ["TS", "NOTE"]);
        assert!(parsed.flag("fail-on-limitations"));
        assert_eq!(parsed.positional, ["extra"]);
        assert_eq!(parse(&[]).expect("parses").command, "help");
    }

    /// Guards INT-001: malformed command lines are rejected with a usage error.
    /// A misspelled or repeated option must never be silently ignored.
    #[test]
    fn rejects_malformed_lines() {
        assert!(matches!(
            parse(&args(&["compare", "--key"])),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            parse(&args(&["compare", "--key", "A", "--key", "B"])),
            Err(CliError::Usage(_))
        ));
        let parsed = parse(&args(&["compare", "--kye", "A"])).expect("parses");
        assert!(matches!(
            parsed.check_known(&["key"]),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(parsed.require("key"), Err(CliError::Usage(_))));
    }
}
