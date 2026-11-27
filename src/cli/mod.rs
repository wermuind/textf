mod core;
mod parser;
mod reference;

use core::{CommandLineArgument, CommandLineFlag, CommandLineOption, UsageExample};
pub use core::ExecuteOptions;
pub use parser::parse_args;
pub use reference::{print_version, print_reference};

/* --- --- --- */

static NAME: &str = env!("CARGO_PKG_NAME");
static VERSION: &str = env!("CARGO_PKG_VERSION");
static SEE_ALSO: &str = "Source code at https://github.com/wermuind/textf";

static ARGUMENTS: &[CommandLineArgument] = &[CommandLineArgument {
    name: "path",
    description: "Path to the formatted file or directory",
}];

static FLAGS: &[CommandLineFlag] = &[
    CommandLineFlag {
        name: "version", alias: Some('v'),
        description: "Print the version number",
    },
    CommandLineFlag {
        name: "help", alias: Some('h'),
        description: "Print the CLI reference",
    },
    CommandLineFlag {
        name: "trim", alias: None,
        description: "Force trim trailing whitespace",
    },
    CommandLineFlag {
        name: "no-trim", alias: None,
        description: "Never trim trailing whitespace",
    },
    CommandLineFlag {
        name: "newline", alias: None,
        description: "Force insert final newline",
    },
    CommandLineFlag {
        name: "no-newline", alias: None,
        description: "Never insert final newline",
    },
    CommandLineFlag {
        name: "recursive", alias: Some('r'),
        description: "Recursively traverse the directory",
    },
];

static OPTIONS: &[CommandLineOption] = &[
    CommandLineOption {
        name: "eol", alias: None, arg_name: "TYPE",
        description: "Line ending style (CR, LF, CRLF)",
    },
    CommandLineOption {
        name: "ext", alias: Some('e'), arg_name: "E,E,E",
        description: "One or more comma-separated file extensions to format",
    },
];

static USAGE_EXAMPLES: &[UsageExample] = &[
    UsageExample {
        input: "README.md --no-trim --no-newline",
        description: "Just replace line ending style",
    },
    UsageExample {
        input: "\"C:\\Users\\User\\Scripts\" --ext=bat,ps1 --eol=crlf",
        description: "Use CRLF line ending style for Windows scripting files",
    },
];
