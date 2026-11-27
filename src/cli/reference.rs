use super::{ARGUMENTS, FLAGS, OPTIONS};
use super::{NAME, SEE_ALSO, USAGE_EXAMPLES, VERSION};

pub fn print_version() {
    println!("{}", VERSION);
}

pub fn print_reference() {
    print_synopsis();
    print_options();
    print_examples();
    print_see_also();
}

fn print_synopsis() {
    let mut buffer = String::with_capacity(64);

    for arg in ARGUMENTS {
        buffer.push('<');
        buffer.push_str(arg.name);
        buffer.push_str("> ");
    }
    buffer.push_str("[OPTIONS]");

    if ARGUMENTS.len() == 1 {
        let arg = &ARGUMENTS[0];
        buffer.push_str(format!("\n\n  where <{}> - {}", arg.name, arg.description).as_str());
    } else if !ARGUMENTS.is_empty() {
        buffer.push_str("\n\n  where:");
        for arg in ARGUMENTS {
            buffer.push_str(format!("\n    <{}> - {}", arg.name, arg.description).as_str());
        }
    }
    print!("SYNOPSIS\n  {} {}", NAME, buffer);
}

fn print_options() {
    let mut buffer = String::with_capacity(128);

    for f in FLAGS {
        buffer.push_str("  ");
        if let Some(a) = f.alias {
            buffer.push('-');
            buffer.push(a);
            buffer.push_str(", ");
        }
        buffer.push_str("--");
        buffer.push_str(f.name);
        buffer.push_str("\n    ");
        buffer.push_str(f.description);
        buffer.push_str("\n\n");
    }

    for o in OPTIONS {
        buffer.push_str("  ");
        if let Some(a) = o.alias {
            buffer.push('-');
            buffer.push(a);
            buffer.push_str(", ");
        }
        buffer.push_str("--");
        buffer.push_str(o.name);
        buffer.push('=');
        buffer.push_str(o.arg_name);
        buffer.push_str("\n    ");
        buffer.push_str(o.description);
        buffer.push_str("\n\n");
    }
    buffer.truncate(buffer.len() - 2);
    print!("\n\nOPTIONS\n{}", buffer);
}

fn print_examples() {
    if USAGE_EXAMPLES.is_empty() { return; }
    let mut buffer = String::with_capacity(64);

    for e in USAGE_EXAMPLES {
        buffer.push_str(&format!("  {}:\n    {} {}\n\n", e.description, NAME, e.input));
    }
    buffer.truncate(buffer.len() - 2);
    print!("\n\nEXAMPLES\n{}", buffer);
}

fn print_see_also() {
    print!("\n\nSEE ALSO\n  {}\n", SEE_ALSO);
}
