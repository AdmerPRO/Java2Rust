use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use crate::{
    formatter::format_rust,
    parser::{ProjectClasses, inspect_class, translate_project_class},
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
            java_files(&entry.path(), files)?;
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

fn module_name(class: &str) -> String {
    let mut name = String::new();
    let characters: Vec<char> = class.chars().collect();
    for (index, &character) in characters.iter().enumerate() {
        if character.is_ascii_uppercase()
            && index > 0
            && (characters[index - 1].is_ascii_lowercase()
                || characters[index - 1].is_ascii_digit()
                || characters
                    .get(index + 1)
                    .is_some_and(char::is_ascii_lowercase))
        {
            name.push('_');
        }
        name.push(character.to_ascii_lowercase());
    }
    name
}

pub(crate) fn generate(input: &Path, output: Option<&Path>) -> Result<(), String> {
    let mut files = Vec::new();
    java_files(input, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err("The project directory contains no Java files".into());
    }

    let mut classes = ProjectClasses::new();
    let mut sources = BTreeMap::new();
    let mut package = None;
    let mut module_names = HashSet::new();
    for file in files {
        let source = fs::read_to_string(&file)
            .map_err(|error| format!("Could not read {}: {error}", file.display()))?;
        let info =
            inspect_class(&source).map_err(|error| format!("{}: {error}", file.display()))?;
        if info.package.is_empty() {
            return Err("Multifile projects require a package declaration".into());
        }
        if file.file_stem().and_then(|name| name.to_str()) != Some(info.name.as_str()) {
            return Err(format!(
                "Class {} must be in a file named {}.java",
                info.name, info.name
            ));
        }
        if package
            .as_ref()
            .is_some_and(|package| package != &info.package)
        {
            return Err("All classes in a project must belong to the same package".into());
        }
        package = Some(info.package.clone());
        let module = module_name(&info.name);
        if module == "mod" || !module_names.insert(module) {
            return Err(format!(
                "Conflicting Rust module name for class {}",
                info.name
            ));
        }
        let name = info.name.clone();
        if classes.insert(name.clone(), info).is_some() {
            return Err(format!("Duplicate class: {name}"));
        }
        sources.insert(name, source);
    }
    let main = classes
        .get("Main")
        .and_then(|info| info.methods.get("main"));
    if !main.is_some_and(|main| main.is_main && !main.private) {
        return Err(
            "The project requires Main.java with a non-private static void main(String[] args)"
                .into(),
        );
    }
    let package = package.unwrap();
    let project_name = package.last().unwrap();
    let output = output.unwrap_or(input);
    // Translate and format every file before writing anything to the output tree.
    let mut generated = BTreeMap::new();
    generated.insert(PathBuf::from("Cargo.toml"), format!("[package]\nname = \"{project_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"));
    let entry = format!(
        "mod {};\n\nuse {}::Main;\n\nfn main() {{\n    Main::main();\n}}\n",
        package[0],
        package.join("::")
    );
    generated.insert(PathBuf::from("src/main.rs"), format_rust(&entry)?);
    let mut directory = PathBuf::from("src");
    for (index, segment) in package.iter().enumerate() {
        directory.push(segment);
        if let Some(next) = package.get(index + 1) {
            generated.insert(
                directory.join("mod.rs"),
                format_rust(&format!("pub(crate) mod {next};\n"))?,
            );
        }
    }
    let mut modules = String::new();
    for (name, source) in &sources {
        let module = module_name(name);
        let rust = translate_project_class(source, &classes)
            .map_err(|error| format!("{name}.java: {error}"))?;
        generated.insert(directory.join(format!("{module}.rs")), format_rust(&rust)?);
        modules.push_str(&format!(
            "mod {module};\npub(crate) use {module}::{name};\n"
        ));
    }
    generated.insert(directory.join("mod.rs"), format_rust(&modules)?);
    for (relative, content) in generated {
        let path = output.join(relative);
        fs::create_dir_all(path.parent().unwrap())
            .map_err(|error| format!("Could not create output directory: {error}"))?;
        fs::write(&path, content)
            .map_err(|error| format!("Could not write {}: {error}", path.display()))?;
    }
    Ok(())
}
