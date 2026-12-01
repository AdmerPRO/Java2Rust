use std::collections::BTreeMap;

// Tokens retain literals as a whole; whitespace inside a string is never discarded.
pub(crate) type Comments = BTreeMap<usize, Vec<String>>;

pub(crate) fn tokenize(source: &str) -> Result<(Vec<String>, Comments), String> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut comments = Comments::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            comments
                .entry(tokens.len())
                .or_default()
                .push(chars[start..i].iter().collect());
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            let start = i;
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            if i + 1 >= chars.len() {
                return Err("Unterminated comment".into());
            }
            i += 2;
            // Rust nests block comments; Java does not. Use line comments for
            // this unusual case so Java comment contents cannot break Rust.
            let comment: String = chars[start..i].iter().collect();
            let comment = if comment[2..comment.len() - 2].contains("/*") {
                comment
                    .lines()
                    .map(|line| format!("// {line}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                comment
            };
            comments.entry(tokens.len()).or_default().push(comment);
            continue;
        }
        let start = i;
        if c == '"' {
            i += 1;
            loop {
                match chars.get(i) {
                    None | Some('\n') => return Err("Unterminated string literal".into()),
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some('\\') => i += 2,
                    _ => i += 1,
                }
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
        } else if c.is_ascii_digit() {
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
        } else {
            i += 1;
            let pair: String = chars[start..chars.len().min(i + 1)].iter().collect();
            if ["==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-="].contains(&pair.as_str())
            {
                i += 1;
            } else if !"{}()[];,.+-*/%<>=!".contains(c) {
                return Err(format!("Unsupported character: {c}"));
            }
        }
        tokens.push(chars[start..i].iter().collect());
    }
    Ok((tokens, comments))
}
