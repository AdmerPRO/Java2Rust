mod modules;

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use crate::{
    names::qualified_name,
    parser::{ProjectClasses, Visibility, inspect_class, translate_project_class},
};

fn java_files(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(directory)
        .map_err(|error| format!("Could not read directory {}: {error}", directory.display()))?
    {
        let entry = entry.map_err(|error| format!("Could not read directory entry: {error}"))?;
        let kind = entry
            .file_type()
            .map_err(|error| format!("Could not read file type: {error}"))?;
        if kind.is_dir() {
            if entry.file_name() != "target" && entry.file_name() != ".git" {
                java_files(&entry.path(), files)?;
            }
        } else if kind.is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "java")
        {
            files.push(entry.path());
        }
    }
    Ok(())
}

fn select_entry<'a>(
    classes: &'a ProjectClasses,
    requested: Option<&str>,
) -> Result<&'a str, String> {
    let mut candidates: Vec<_> = classes
        .iter()
        .filter(|(_, class)| {
            class
                .methods
                .get("main")
                .is_some_and(|method| method.is_main && method.visibility == Visibility::Public)
        })
        .map(|(full, _)| full.as_str())
        .collect();
    candidates.sort();
    if let Some(requested) = requested {
        if candidates.contains(&requested) {
            return Ok(classes.get_key_value(requested).unwrap().0.as_str());
        }
        return Err(format!(
            "Unknown entry point or main is not public: {requested}"
        ));
    }
    match candidates.len() {
        0 => {
            Err("The project requires a public static void main(String[] args) entry point".into())
        }
        1 => Ok(candidates[0]),
        _ => Err(format!(
            "Multiple entry points found; select one with --main <fully.qualified.Class>: {}",
            candidates.join(", ")
        )),
    }
}

pub(crate) fn generate(
    input: &Path,
    output: Option<&Path>,
    main: Option<&str>,
) -> Result<(), String> {
    let mut files = Vec::new();
    java_files(input, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err("The project directory contains no Java files".into());
    }

    let mut classes = ProjectClasses::new();
    let mut sources = BTreeMap::new();
    for file in files {
        let source = fs::read_to_string(&file)
            .map_err(|error| format!("Could not read {}: {error}", file.display()))?;
        let info =
            inspect_class(&source).map_err(|error| format!("{}: {error}", file.display()))?;
        if file.file_stem().and_then(|name| name.to_str()) != Some(info.name.as_str()) {
            return Err(format!(
                "Class {} must be in a file named {}.java",
                info.name, info.name
            ));
        }
        let name = qualified_name(&info.package, &info.name);
        if classes.insert(name.clone(), info).is_some() {
            return Err(format!("Duplicate class: {name}"));
        }
        sources.insert(name, source);
    }
    let entry_name = select_entry(&classes, main)?;
    let entry = &classes[entry_name];
    let project_name = entry
        .package
        .last()
        .map(String::as_str)
        .unwrap_or("java_project");
    let output = output.unwrap_or(input);
    // Resolve every source before writing any output, including imports and access.
    let mut translated = BTreeMap::new();
    for (full, source) in &sources {
        translated.insert(
            full.clone(),
            translate_project_class(source, &classes)
                .map_err(|error| format!("{full}: {error}"))?,
        );
    }
    let mut generated = modules::render(&classes, &translated, entry)?;
    generated.insert(PathBuf::from("Cargo.toml"), format!("[package]\nname = \"{project_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"));
    for (relative, content) in generated {
        let path = output.join(relative);
        fs::create_dir_all(path.parent().unwrap())
            .map_err(|error| format!("Could not create output directory: {error}"))?;
        fs::write(&path, content)
            .map_err(|error| format!("Could not write {}: {error}", path.display()))?;
    }
    Ok(())
}
