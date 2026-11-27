mod cli;
mod format;
mod handling;

use cli::{ExecuteOptions, parse_args, print_reference, print_version};
use format::LineEnding;
use handling::{UserOptions, UserFormatOptions, format_path};

fn main() {
    let options = match parse_args(std::env::args_os()) {
        Ok(opts) => opts,
        Err(e) => { eprintln!("Failed to process command line arguments: {e}"); return; }
    };
    if options.flag("help") {
        return print_reference();
    }
    if options.flag("version") {
        return print_version();
    }
    if let Some(path) = options.argument(0) {
        let user_options = match build_user_options(&options) {
            Ok(opts) => opts,
            Err(message) => { eprintln!("{message}"); return; }
        };
        format_path(std::path::Path::new(path), &user_options);
    } else {
        print_reference();
    }
}

fn build_user_options(exec: &ExecuteOptions) -> Result<UserOptions, &str> {
    let format = build_user_format_options(exec)?;
    let recursive = exec.flag("recursive");
    let mut extensions: Vec<String> = Vec::new();

    if let Some(raw_extensions) = exec.option("ext") {
        for ext in raw_extensions.split(',') {
            if ext.is_empty() {
                continue;
            }
            if !ext.bytes().all(|b| b.is_ascii_alphabetic()) {
                return Err("Invalid file extension: alphabetic expected");
            }
            extensions.push(ext.to_ascii_lowercase());
        }
    }
    Ok(UserOptions { format, recursive, extensions })
}

fn build_user_format_options(exec: &ExecuteOptions) -> Result<UserFormatOptions, &str> {
    let trim_trailing_whitespace = match (exec.flag("trim"), exec.flag("no-trim")) {
        (true, true) => return Err("Conflicting flags: --trim and --no-trim"),
        (true, false) => Some(true),
        (false, true) => Some(false),
        (false, false) => None,
    };
    let insert_final_newline = match (exec.flag("newline"), exec.flag("no-newline")) {
        (true, true) => return Err("Conflicting flags: --newline and --no-newline"),
        (true, false) => Some(true),
        (false, true) => Some(false),
        (false, false) => None,
    };
    let line_ending = match exec.option("eol") {
        Some(s) if s.eq_ignore_ascii_case("cr") => Some(LineEnding::CR),
        Some(s) if s.eq_ignore_ascii_case("lf") => Some(LineEnding::LF),
        Some(s) if s.eq_ignore_ascii_case("crlf") => Some(LineEnding::CRLF),
        _ => return Err("Invalid EOL option: possible values are \"cr\", \"lf\" and \"crlf\""),
    };
    Ok(UserFormatOptions { line_ending, trim_trailing_whitespace, insert_final_newline })
}
