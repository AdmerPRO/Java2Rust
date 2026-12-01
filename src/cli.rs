use std::{env, fs};

use crate::{formatter::format_rust, parser::translate};

pub(crate) fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut input = None;
    let mut output = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--file" if input.is_none() => {
                input = Some(args.next().ok_or("Missing path after --file")?)
            }
            "--output" if output.is_none() => {
                output = Some(args.next().ok_or("Missing path after --output")?)
            }
            "--help" | "-h" => {
                println!("Usage: cargo run -- --file <file.java> [--output <file.rs>]");
                return Ok(());
            }
            _ => return Err(format!("Unknown or duplicate argument: {arg}")),
        }
    }
    let input = input.ok_or("Usage: cargo run -- --file <file.java> [--output <file.rs>]")?;
    let output = output
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(&input).with_extension("rs"));
    if output == std::path::Path::new(&input)
        || fs::canonicalize(&output)
            .ok()
            .is_some_and(|path| fs::canonicalize(&input).ok().as_ref() == Some(&path))
    {
        return Err("Input and output files must be different".into());
    }
    let source = fs::read_to_string(&input).map_err(|e| format!("Could not read {input}: {e}"))?;
    let translated = format_rust(&translate(&source)?)?;
    fs::write(&output, translated)
        .map_err(|e| format!("Could not write {}: {e}", output.display()))?;
    Ok(())
}
