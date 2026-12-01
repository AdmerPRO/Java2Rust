use std::{env, fs, path::Path};

use crate::{formatter::format_rust, parser::translate, project};

const USAGE: &str = "Usage:\n  cargo run -- --file <file.java> [--output <file.rs>]\n  cargo run -- --project <directory> [--output <project-directory>] [--main <fully.qualified.Class>]";

pub(crate) fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut input = None;
    let mut output = None;
    let mut project_input = None;
    let mut main = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--file" if input.is_none() && project_input.is_none() => {
                input = Some(args.next().ok_or("Missing path after --file")?)
            }
            "--project" if project_input.is_none() && input.is_none() => {
                project_input = Some(args.next().ok_or("Missing path after --project")?)
            }
            "--output" if output.is_none() => {
                output = Some(args.next().ok_or("Missing path after --output")?)
            }
            "--main" if main.is_none() => {
                main = Some(args.next().ok_or("Missing class name after --main")?)
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("Unknown or duplicate argument: {arg}")),
        }
    }
    if let Some(directory) = project_input {
        return project::generate(
            Path::new(&directory),
            output.as_deref().map(Path::new),
            main.as_deref(),
        );
    }
    if main.is_some() {
        return Err("--main requires --project".into());
    }
    let input = input.ok_or(USAGE)?;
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
