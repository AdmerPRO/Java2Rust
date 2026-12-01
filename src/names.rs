pub(crate) fn qualified_name(package: &[String], name: &str) -> String {
    if package.is_empty() {
        name.to_owned()
    } else {
        format!("{}.{name}", package.join("."))
    }
}

pub(crate) fn rust_identifier(name: &str) -> String {
    match name {
        "self" | "Self" | "super" | "crate" => format!("__java_{name}"),
        "as" | "async" | "await" | "break" | "const" | "continue" | "dyn" | "else" | "enum"
        | "extern" | "false" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match"
        | "mod" | "move" | "mut" | "pub" | "ref" | "return" | "static" | "struct" | "trait"
        | "true" | "type" | "unsafe" | "use" | "where" | "while" | "abstract" | "become"
        | "box" | "do" | "final" | "macro" | "override" | "priv" | "try" | "typeof" | "unsized"
        | "virtual" | "yield" | "gen" => format!("r#{name}"),
        _ => name.to_owned(),
    }
}

pub(crate) fn rust_class_path(package: &[String], name: &str) -> String {
    let mut segments: Vec<_> = package.iter().map(|name| rust_identifier(name)).collect();
    segments.push(name.to_owned());
    format!("crate::{}", segments.join("::"))
}

pub(crate) fn module_name(class: &str) -> String {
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
