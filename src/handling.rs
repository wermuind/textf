use std::path::Path;
use super::format::{FormatOptions, LineEnding, format_content};

pub struct UserOptions {
    pub format: UserFormatOptions,
    pub recursive: bool,
    pub extensions: Vec<String>,
}

pub struct UserFormatOptions {
    pub line_ending: Option<LineEnding>,
    pub trim_trailing_whitespace: Option<bool>,
    pub insert_final_newline: Option<bool>,
}

pub fn format_path(path: &Path, options: &UserOptions) {
    let file_type = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.file_type(),
        Err(err) => { report_io_error("get metadata", path, &err); return; }
    };
    if file_type.is_symlink() {
        println!("Skipping symbolic link: {:?}", path);
    } else if file_type.is_file() {
        format_file(path, options);
    } else if file_type.is_dir() {
        let _ = format_directory(path, options);
    } else {
        eprintln!("Unsupported file type: {:?}", path);
    }
}

fn format_file(path: &Path, options: &UserOptions) {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        Err(err) => { report_io_error("read file", path, &err); return; }
    };
    let ext = path.extension().and_then(std::ffi::OsStr::to_str).unwrap_or("").to_ascii_lowercase();
    if !options.extensions.is_empty() && !options.extensions.contains(&ext) { return; }

    let format_options = file_format_options(&ext, &options.format);
    let formatted = format_content(&content, &format_options);

    if let Err(err) = std::fs::write(path, formatted) {
        report_io_error("write file", path, &err);
    }
}

fn format_directory(path: &Path, options: &UserOptions) -> std::io::Result<()> {
    for entry in std::fs::read_dir(path)? {
        let entry_path = match entry {
            Ok(entry) => entry.path(),
            Err(err) => { report_io_error("read directory entry", path, &err); continue; }
        };
        let metadata = match std::fs::symlink_metadata(&entry_path) {
            Ok(metadata) => metadata,
            Err(err) => { report_io_error("get file metadata", &entry_path, &err); continue; }
        };
        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            println!("Skipping symbolic link: {:?}", entry_path);
        } else if file_type.is_file() {
            format_file(&entry_path, options);
        } else if file_type.is_dir() {
            if options.recursive {
                if let Err(err) = format_directory(&entry_path, options) {
                    report_io_error("read directory", &entry_path, &err);
                }
            }
        } else {
            println!("Unsupported file type: {:?}", entry_path);
        }
    }

    Ok(())
}

/// If any option is not specified, the value is inferred based on the file extension.
fn file_format_options(ext: &str, user_options: &UserFormatOptions) -> FormatOptions {
    let mut line_ending = user_options.line_ending;
    let mut trim_trailing_whitespace = user_options.trim_trailing_whitespace;

    if line_ending.is_none() && matches!(ext, "bat" | "cmd" | "ps1" | "csv") {
        line_ending = Some(LineEnding::CRLF);
    }
    if trim_trailing_whitespace.is_none() && matches!(ext, "md" | "mdx" | "csv" | "diff") {
        trim_trailing_whitespace = Some(false);
    }
    FormatOptions {
        line_ending: line_ending.unwrap_or(LineEnding::LF),
        trim_trailing_whitespace: trim_trailing_whitespace.unwrap_or(true),
        insert_final_newline: user_options.insert_final_newline.unwrap_or(true),
    }
}

fn report_io_error(action: &str, path: &Path, err: &std::io::Error) {
    eprintln!("Cannot {} {:?}: {}", action, path, err);
}
