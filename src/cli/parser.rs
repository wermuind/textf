use std::collections::{HashMap, HashSet};
use std::env::ArgsOs;
use std::ffi::{OsStr, OsString};

use super::{ARGUMENTS, FLAGS, OPTIONS};
use super::core::{CommandLineFlag, CommandLineOption, ExecuteOptions, FlagSet, OptionMap};

pub fn parse_args(args: ArgsOs) -> Result<ExecuteOptions, ParseError> {
    let argv: Vec<OsString> = args.collect();
    let mut args: Vec<OsString> = Vec::new();
    let mut flags: FlagSet = HashSet::new();
    let mut options: OptionMap = HashMap::new();

    let mut i: usize = 1;
    let mut no_opts = false;

    while i < argv.len() {
        let argument = &argv[i];
        let argument_length = argument.len();
        let argument_bytes = argument.as_encoded_bytes();

        if argument_length == 0 {
            return Err(ParseError::EmptyArgument);
        }
        if argument_bytes[0] != b'-' || no_opts {
            if args.len() < ARGUMENTS.len() {
                args.push(argument.clone());
                i += 1; continue;
            } else {
                return Err(ParseError::UnexpectedArgument(argument.clone()));
            }
        }

        if argument_length == 1 { // "-"
            return Err(ParseError::SingleDash);
        }
        if argument_bytes[1] == b'-' {
            if argument_length == 2 { // "--"
                no_opts = true;
                i += 1; continue;
            }

            let mut name = &argument_bytes[2..];
            if let Some(option) = flag_by_name(name) {
                flags.insert(option.name);
                i += 1; continue;
            }
            let value: OsString;
            let equal_idx = name.iter().position(|&b| b == b'=');

            if equal_idx.is_none() {
                i += 1;
                if let Some(next) = argv.get(i) {
                    value = next.clone();
                } else {
                    return Err(ParseError::NoOptionValue(argument.clone()));
                }
            } else {
                value = unsafe {
                    OsStr::from_encoded_bytes_unchecked(&name[equal_idx.unwrap() + 1..]).to_os_string()
                };
                name = &name[..equal_idx.unwrap()];
            }
            if let Some(flag) = option_by_name(name) {
                options.insert(flag.name, value);
            } else {
                return Err(ParseError::UnknownOption(argument.clone()));
            }
        } else {
            let name: String = String::from_utf8_lossy(&argument_bytes[1..]).into_owned();
            if name.len() == 1 {
                let alias = name.chars().next().unwrap();
                if let Some(flag) = flag_by_alias(alias) {
                    flags.insert(flag.name);
                    i +=1; continue;
                } else {
                    if let Some(option) = option_by_alias(alias) {
                        i += 1;
                        if let Some(next) = argv.get(i) {
                            options.insert(option.name, next.clone());
                        } else {
                            return Err(ParseError::NoOptionValue(argument.clone()));
                        }
                    } else {
                        return Err(ParseError::UnknownOption(argument.clone()));
                    }
                }
            } else {
                for ch in name.chars() {
                    match flag_by_alias(ch) {
                        Some(f) => { flags.insert(f.name); }
                        None => return Err(ParseError::UnknownAlias(ch))
                    }
                }
            }
        }
        i += 1;
    }
    Ok(ExecuteOptions::new(args, flags, options))
}

fn flag_by_name(name: &[u8]) -> Option<&'static CommandLineFlag> {
    FLAGS.iter().find_map(|f| if f.name.as_bytes() == name { Some(f) } else { None })
}
fn flag_by_alias(alias: char) -> Option<&'static CommandLineFlag> {
    FLAGS.iter().find_map(|f| if f.alias == Some(alias) { Some(f) } else { None })
}

fn option_by_name(name: &[u8]) -> Option<&'static CommandLineOption> {
    OPTIONS.iter().find_map(|f| if f.name.as_bytes() == name { Some(f) } else { None })
}
fn option_by_alias(alias: char) -> Option<&'static CommandLineOption> {
    OPTIONS.iter().find_map(|o| if o.alias == Some(alias) { Some(o) } else { None })
}

/* --- ParseError --- */

pub enum ParseError {
    EmptyArgument,
    SingleDash,
    UnexpectedArgument(OsString),
    UnknownAlias(char),
    UnknownOption(OsString),
    NoOptionValue(OsString),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::EmptyArgument => {
                write!(f, "Empty argument is not valid")
            }
            ParseError::SingleDash => {
                write!(f, "\"-\" token is not valid")
            }
            ParseError::UnexpectedArgument(name) => {
                write!(f, "Unexpected argument \"{}\"", name.to_string_lossy())
            }
            ParseError::UnknownAlias(a) => {
                write!(f, "Unknown alias \"{}\"", a)
            }
            ParseError::UnknownOption(name) => {
                write!(f, "Unknown option \"{}\"", name.to_string_lossy())
            }
            ParseError::NoOptionValue(name) => {
                write!(f, "Option \"{}\" must have a value", name.to_string_lossy())
            }
        }
    }
}
