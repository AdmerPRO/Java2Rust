use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use crate::{
    formatter::format_rust,
    names::{module_name, rust_class_path, rust_identifier},
    parser::{ClassInfo, ProjectClasses},
};

#[derive(Default)]
struct PackageNode {
    children: BTreeSet<String>,
    classes: BTreeSet<String>,
}

pub(super) fn render(
    classes: &ProjectClasses,
    translated: &BTreeMap<String, String>,
    entry: &ClassInfo,
) -> Result<BTreeMap<PathBuf, String>, String> {
    let mut packages: BTreeMap<Vec<String>, PackageNode> = BTreeMap::new();
    packages.entry(Vec::new()).or_default();
    for (full, class) in classes {
        for (index, segment) in class.package.iter().enumerate() {
            packages
                .entry(class.package[..index].to_vec())
                .or_default()
                .children
                .insert(segment.clone());
        }
        packages
            .entry(class.package.clone())
            .or_default()
            .classes
            .insert(full.clone());
    }
    let mut generated = BTreeMap::new();
    for (package, node) in &packages {
        let mut directory = PathBuf::from("src");
        directory.extend(package);
        let mut code = String::new();
        let mut occupied = BTreeSet::new();
        for child in &node.children {
            let identifier = rust_identifier(child);
            if !occupied.insert(identifier.clone()) {
                return Err(format!("Conflicting Rust package module: {child}"));
            }
            // Explicit paths also handle a root Java package named main.
            if (package.is_empty() && child == "main")
                || child == "mod"
                || identifier.starts_with("__java_")
            {
                code.push_str(&format!("#[path = \"{child}/mod.rs\"]\n"));
            }
            code.push_str(&format!("pub(crate) mod {identifier};\n"));
        }
        let mut file_names = node.children.clone();
        file_names.insert("mod".into());
        if package.is_empty() {
            file_names.insert("main".into());
        }
        for full in &node.classes {
            let class = &classes[full];
            if node.children.contains(&class.name) {
                return Err(format!(
                    "Class {full} conflicts with a subpackage of the same name"
                ));
            }
            let mut module = module_name(&class.name);
            while file_names.contains(&module) || occupied.contains(&rust_identifier(&module)) {
                module = format!("_class_{module}");
            }
            file_names.insert(module.clone());
            let identifier = rust_identifier(&module);
            occupied.insert(identifier.clone());
            if identifier.starts_with("__java_") {
                code.push_str(&format!("#[path = \"{module}.rs\"]\n"));
            }
            code.push_str(&format!(
                "mod {identifier};\npub(crate) use {identifier}::{};\n",
                class.name
            ));
            generated.insert(
                directory.join(format!("{module}.rs")),
                format_rust(&translated[full])?,
            );
        }
        if package.is_empty() {
            let mut entry_name = entry.name.clone();
            if !entry.package.is_empty() {
                let root_classes: BTreeSet<_> = node
                    .classes
                    .iter()
                    .map(|full| &classes[full].name)
                    .collect();
                while root_classes.contains(&entry_name) || occupied.contains(&entry_name) {
                    entry_name.insert(0, '_');
                }
                let alias = if entry_name == entry.name {
                    String::new()
                } else {
                    format!(" as {entry_name}")
                };
                code.push_str(&format!(
                    "\nuse {}{alias};\n",
                    rust_class_path(&entry.package, &entry.name)
                ));
            }
            code.push_str(&format!("\nfn main() {{\n    {entry_name}::main();\n}}\n"));
            generated.insert(directory.join("main.rs"), format_rust(&code)?);
        } else {
            generated.insert(directory.join("mod.rs"), format_rust(&code)?);
        }
    }
    Ok(generated)
}
