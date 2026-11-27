use std::collections::{HashMap, HashSet};
use std::ffi::OsString;

/// The positional argument.
pub struct CommandLineArgument {
    /// The argument name (for CLI reference only).
    pub name: &'static str,
    /// The argument description (for CLI reference only).
    pub description: &'static str,
}

/// An option is an optional command line argument.
pub struct CommandLineOption {
    /// The name of the option.
    pub name: &'static str,
    /// The one-letter abbreviation of the option.
    pub alias: Option<char>,
    /// The name of the option argument (for CLI reference only).
    pub arg_name: &'static str,
    /// The option description (for CLI reference only).
    pub description: &'static str,
}

/// A flag is an option that takes no argument and represents a boolean switch.
pub struct CommandLineFlag {
    /// The name of the flag.
    pub name: &'static str,
    /// The one-letter abbreviation of the flag.
    pub alias: Option<char>,
    /// The flag description (for CLI reference only).
    pub description: &'static str,
}

/// An example explaining some specific input.
pub struct UsageExample {
    /// The command line input.
    pub input: &'static str,
    /// The description for input.
    pub description: &'static str,
}

/* --- Execute Options --- */

/// The resulting set of flags passed via command line.
pub type FlagSet = HashSet<&'static str>;
/// The resulting set of options with values passed via command line.
pub type OptionMap = HashMap<&'static str, OsString>;

pub struct ExecuteOptions {
    args: Vec<OsString>,
    flags: FlagSet,
    options: OptionMap,
}

impl ExecuteOptions {
    pub fn new(args: Vec<OsString>, flags: FlagSet, options: OptionMap) -> ExecuteOptions {
        Self { args, flags, options }
    }
    pub fn argument(&self, idx: usize) -> Option<&OsString> {
        self.args.get(idx)
    }
    pub fn flag(&self, name: &str) -> bool {
        self.flags.contains(name)
    }
    pub fn option(&self, name: &str) -> Option<&str> {
        self.options.get(name)?.to_str()
    }
}
