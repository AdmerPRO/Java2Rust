use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    process::ExitCode,
};

// Tokens retain literals as a whole; whitespace inside a string is never discarded.
type Comments = BTreeMap<usize, Vec<String>>;

fn tokenize(source: &str) -> Result<(Vec<String>, Comments), String> {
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

#[derive(Clone, Copy, PartialEq)]
enum Type {
    Int,
    Bool,
    String,
    Void,
}
impl Type {
    fn rust(self) -> &'static str {
        match self {
            Self::Int => "i32",
            Self::Bool => "bool",
            Self::String => "String",
            Self::Void => "()",
        }
    }
}
struct Expr {
    code: String,
    kind: Type,
}
struct Parser {
    comments: Comments,
    tokens: Vec<String>,
    pos: usize,
    scopes: Vec<HashMap<String, Type>>,
    methods: HashMap<String, Type>,
}
impl Parser {
    fn comments_here(&mut self) -> String {
        self.comments_through(self.pos + 1)
    }
    fn comments_through(&mut self, boundary: usize) -> String {
        let remaining = self.comments.split_off(&boundary);
        let ready = std::mem::replace(&mut self.comments, remaining);
        ready
            .into_values()
            .flatten()
            .map(|c| format!("{c}\n"))
            .collect()
    }
    fn peek(&self) -> &str {
        self.tokens
            .get(self.pos)
            .map(String::as_str)
            .unwrap_or("<end of file>")
    }
    fn take(&mut self, token: &str) -> bool {
        if self.peek() == token {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, token: &str) -> Result<(), String> {
        if self.take(token) {
            Ok(())
        } else {
            Err(format!(
                "Expected `{token}`, found `{}` (token {})",
                self.peek(),
                self.pos + 1
            ))
        }
    }
    fn name(&mut self) -> Result<String, String> {
        let name = self.peek().to_owned();
        let mut chars = name.chars();
        if !chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Expected an identifier, found `{name}`"));
        }
        if [
            "self", "Self", "super", "crate", "fn", "let", "mut", "match", "move", "ref", "type",
            "use", "mod", "pub", "impl", "trait", "where", "loop", "in", "as", "enum", "struct",
            "const", "async", "await", "dyn", "unsafe", "extern", "static",
        ]
        .contains(&name.as_str())
        {
            return Err(format!("Identifier `{name}` is a reserved Rust keyword"));
        }
        self.pos += 1;
        Ok(name)
    }
    fn ty(&mut self) -> Result<Type, String> {
        let kind = match self.peek() {
            "int" => Type::Int,
            "boolean" => Type::Bool,
            "String" => Type::String,
            "void" => Type::Void,
            other => return Err(format!("Unsupported type: {other}")),
        };
        self.pos += 1;
        Ok(kind)
    }
    fn lookup(&self, name: &str) -> Result<Type, String> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name).copied())
            .ok_or_else(|| format!("Unknown variable: {name}"))
    }
    fn program(&mut self) -> Result<String, String> {
        let mut package_header = String::new();
        if self.take("package") {
            let mut segments = vec![self.name()?];
            while self.take(".") {
                segments.push(self.name()?);
            }
            self.expect(";")?;
            package_header = format!("// {}/\n\n", segments.join("/"));
        }
        let class_comments = self.comments_here();
        let public = self.take("public");
        self.expect("class")?;
        let class_name = self.name()?;
        self.expect("{")?;
        let class_comments = format!("{class_comments}{}", self.comments_through(self.pos));
        // Predeclare return types so calls to methods declared later work.
        let mut depth = 0;
        for window in self.tokens[self.pos..].windows(3) {
            if window[0] == "{" {
                depth += 1;
            }
            if window[0] == "}" {
                depth -= 1;
            }
            if depth == 0 && window[2] == "(" {
                let kind = match window[0].as_str() {
                    "int" => Some(Type::Int),
                    "boolean" => Some(Type::Bool),
                    "String" => Some(Type::String),
                    "void" => Some(Type::Void),
                    _ => None,
                };
                if let Some(kind) = kind {
                    self.methods.insert(window[1].clone(), kind);
                }
            }
        }
        let visibility = if public { "pub " } else { "" };
        let mut output = format!(
            "{package_header}{class_comments}{visibility}struct {class_name} {{}}\n\nimpl {class_name} {{\n"
        );
        let mut has_main = false;
        loop {
            output.push_str(&self.comments_here());
            if self.take("}") {
                break;
            }
            if self.peek() == "<end of file>" {
                return Err("Unterminated class".into());
            }
            for modifier in ["public", "private", "protected"] {
                self.take(modifier);
            }
            self.expect("static")?;
            let result = self.ty()?;
            let name = self.name()?;
            self.expect("(")?;
            self.scopes = vec![HashMap::new()];
            let mut params = Vec::new();
            if name == "main" {
                if result != Type::Void {
                    return Err("main must return void".into());
                }
                self.expect("String")?;
                self.expect("[")?;
                self.expect("]")?;
                let args = self.name()?;
                self.expect(")")?;
                params.push(format!(
                    "let {args}: Vec<String> = std::env::args().skip(1).collect();"
                ));
                // Array operations are intentionally rejected by the expression parser.
            } else if !self.take(")") {
                loop {
                    let kind = self.ty()?;
                    if kind == Type::Void {
                        return Err("A parameter cannot have type void".into());
                    }
                    let param = self.name()?;
                    self.scopes[0].insert(param.clone(), kind);
                    params.push(format!("{param}: {}", kind.rust()));
                    if self.take(")") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            output.push_str(&self.comments_here());
            let body = self.block()?;
            if name == "main" {
                has_main = true;
                output.push_str(&format!(
                    "fn main() {{\n{}\n{}\n}}\n",
                    params.join("\n"),
                    body
                ));
            } else {
                output.push_str(&format!(
                    "fn {name}({}) -> {} {{\n{body}\n}}\n",
                    params.join(", "),
                    result.rust()
                ));
            }
        }
        let trailing_comments = self.comments_here();
        if self.pos != self.tokens.len() {
            return Err(format!("Unsupported code after the class: {}", self.peek()));
        }
        output.push_str("}\n");
        if has_main {
            output.push_str(&format!("\nfn main() {{\n    {class_name}::main();\n}}\n"));
        }
        output.push_str(&trailing_comments);
        Ok(output)
    }
    fn block(&mut self) -> Result<String, String> {
        self.expect("{")?;
        self.scopes.push(HashMap::new());
        let mut lines = Vec::new();
        loop {
            let comments = self.comments_here();
            if !comments.is_empty() {
                lines.push(comments.trim_end().to_owned());
            }
            if self.take("}") {
                break;
            }
            lines.push(self.statement()?);
        }
        self.scopes.pop();
        Ok(lines.join("\n"))
    }
    fn statement(&mut self) -> Result<String, String> {
        let before = self.comments_here();
        let code = self.statement_inner()?;
        // Comments embedded in expressions are placed before the instruction.
        let embedded = self.comments_through(self.pos);
        Ok(format!("{before}{embedded}{code}"))
    }
    fn statement_inner(&mut self) -> Result<String, String> {
        if self.peek() == "{" {
            return Ok(format!("{{\n{}\n}}", self.block()?));
        }
        if self.take(";") {
            return Ok(";".into());
        }
        if self.take("if") {
            self.expect("(")?;
            let condition = self.expr(0)?;
            self.expect(")")?;
            let body = self.statement()?;
            let mut code = format!("if {} {{\n{body}\n}}", condition.code);
            if self.take("else") {
                code.push_str(&format!(" else {{\n{}\n}}", self.statement()?));
            }
            return Ok(code);
        }
        if self.take("while") {
            self.expect("(")?;
            let condition = self.expr(0)?;
            self.expect(")")?;
            return Ok(format!(
                "while {} {{\n{}\n}}",
                condition.code,
                self.statement()?
            ));
        }
        if self.take("return") {
            if self.take(";") {
                return Ok("return;".into());
            }
            let value = self.expr(0)?;
            self.expect(";")?;
            return Ok(format!("return {};", value.code));
        }
        if self.take("System") {
            self.expect(".")?;
            self.expect("out")?;
            self.expect(".")?;
            let macro_name = if self.take("println") {
                "println"
            } else {
                self.expect("print")?;
                "print"
            };
            self.expect("(")?;
            if self.take(")") {
                self.expect(";")?;
                return Ok(format!("{macro_name}!(\"\");"));
            }
            let value = self.expr(0)?;
            self.expect(")")?;
            self.expect(";")?;
            return Ok(format!("{macro_name}!(\"{{}}\", {});", value.code));
        }
        if ["int", "boolean", "String"].contains(&self.peek()) {
            let kind = self.ty()?;
            let name = self.name()?;
            self.expect("=")?;
            let value = self.expr(0)?;
            self.expect(";")?;
            if value.kind != kind {
                return Err(format!("Incompatible initializer type for `{name}`"));
            }
            self.scopes.last_mut().unwrap().insert(name.clone(), kind);
            return Ok(format!("let mut {name}: {} = {};", kind.rust(), value.code));
        }
        let start = self.pos;
        let name = self.name()?;
        if ["=", "+=", "-=", "++", "--"].contains(&self.peek()) {
            let kind = self.lookup(&name)?;
            let op = self.peek().to_owned();
            self.pos += 1;
            let code = if op == "++" || op == "--" {
                format!("{name} {}= 1;", if op == "++" { "+" } else { "-" })
            } else {
                let value = self.expr(0)?;
                if op == "+=" && kind == Type::String {
                    format!("{name} = format!(\"{{}}{{}}\", {name}, {});", value.code)
                } else {
                    format!("{name} {op} {};", value.code)
                }
            };
            self.expect(";")?;
            return Ok(code);
        }
        self.pos = start;
        let value = self.expr(0)?;
        self.expect(";")?;
        Ok(format!("{};", value.code))
    }
    fn expr(&mut self, minimum: u8) -> Result<Expr, String> {
        let mut left = if self.take("(") {
            let value = self.expr(0)?;
            self.expect(")")?;
            Expr {
                code: format!("({})", value.code),
                kind: value.kind,
            }
        } else if ["!", "-", "+"].contains(&self.peek()) {
            let op = self.peek().to_owned();
            self.pos += 1;
            let value = self.expr(7)?;
            Expr {
                code: if op == "+" {
                    value.code
                } else {
                    format!("({op}{})", value.code)
                },
                kind: value.kind,
            }
        } else if self.peek().starts_with('"') {
            let literal = self.peek().to_owned();
            self.pos += 1;
            // Common escapes have identical Rust syntax; Java-only escapes are rejected.
            let mut chars = literal.chars();
            while let Some(c) = chars.next() {
                if c == '\\'
                    && !matches!(
                        chars.next(),
                        Some('n' | 'r' | 't' | '\\' | '"' | '\'' | '0')
                    )
                {
                    return Err("Unsupported escape sequence in string literal".into());
                }
            }
            Expr {
                code: format!("String::from({literal})"),
                kind: Type::String,
            }
        } else if self.peek().chars().all(|c| c.is_ascii_digit()) {
            let code = self.peek().to_owned();
            self.pos += 1;
            Expr {
                code,
                kind: Type::Int,
            }
        } else if ["true", "false"].contains(&self.peek()) {
            let code = self.peek().to_owned();
            self.pos += 1;
            Expr {
                code,
                kind: Type::Bool,
            }
        } else {
            let name = self.name()?;
            if self.take("(") {
                let kind = *self
                    .methods
                    .get(&name)
                    .ok_or_else(|| format!("Unknown method: {name}"))?;
                let mut args = Vec::new();
                if !self.take(")") {
                    loop {
                        args.push(self.expr(0)?.code);
                        if self.take(")") {
                            break;
                        }
                        self.expect(",")?;
                    }
                }
                Expr {
                    code: format!("Self::{name}({})", args.join(", ")),
                    kind,
                }
            } else {
                let kind = self.lookup(&name)?;
                Expr {
                    code: if kind == Type::String {
                        format!("{name}.clone()")
                    } else {
                        name
                    },
                    kind,
                }
            }
        };
        loop {
            let op = self.peek().to_owned();
            let precedence = match op.as_str() {
                "||" => 1,
                "&&" => 2,
                "==" | "!=" => 3,
                "<" | "<=" | ">" | ">=" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                _ => break,
            };
            if precedence < minimum {
                break;
            }
            self.pos += 1;
            let right = self.expr(precedence + 1)?;
            if op == "+" && (left.kind == Type::String || right.kind == Type::String) {
                left = Expr {
                    code: format!("format!(\"{{}}{{}}\", {}, {})", left.code, right.code),
                    kind: Type::String,
                };
            } else {
                if left.kind == Type::String || right.kind == Type::String {
                    return Err(format!(
                        "String operator `{op}` requires manual translation"
                    ));
                }
                left = Expr {
                    code: format!("({} {op} {})", left.code, right.code),
                    kind: if precedence <= 4 {
                        Type::Bool
                    } else {
                        left.kind
                    },
                };
            }
        }
        Ok(left)
    }
}
fn translate(source: &str) -> Result<String, String> {
    let (tokens, comments) = tokenize(source)?;
    Parser {
        tokens,
        comments,
        pos: 0,
        scopes: Vec::new(),
        methods: HashMap::new(),
    }
    .program()
}
fn format_rust(source: &str) -> Result<String, String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    let mut child = Command::new("rustfmt")
        .args([
            "--edition",
            "2024",
            "--emit",
            "stdout",
            "--config",
            "disable_all_formatting=false,skip_children=true",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!("Could not start rustfmt: {e}. Install it with: rustup component add rustfmt")
        })?;
    let written = child.stdin.take().unwrap().write_all(source.as_bytes());
    let result = child
        .wait_with_output()
        .map_err(|e| format!("Could not collect rustfmt output: {e}"))?;
    written.map_err(|e| format!("Could not send code to rustfmt: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "Rust formatting failed: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    String::from_utf8(result.stdout).map_err(|e| format!("Invalid rustfmt output: {e}"))
}

fn run() -> Result<(), String> {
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
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::Command,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static NEXT: AtomicUsize = AtomicUsize::new(0);

    fn execute(java: &str) -> String {
        let rust = translate(java).expect("translation failed");
        let dir = env::temp_dir().join(format!(
            "java4rust-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("main.rs");
        let binary = dir.join("program");
        fs::write(&source, &rust).unwrap();
        let compiled = Command::new("rustc")
            .arg("--edition=2024")
            .arg("--crate-name=translated")
            .arg(&source)
            .arg("-o")
            .arg(&binary)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "{}\n{rust}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let result = Command::new(&binary).output().unwrap();
        assert!(result.status.success());
        fs::remove_dir_all(dir).unwrap();
        String::from_utf8(result.stdout).unwrap()
    }

    #[test]
    fn class_becomes_struct_with_associated_methods() {
        let rust = translate(include_str!("../test_java_code/BasicsJava.java")).unwrap();
        assert!(rust.starts_with("// test_java_code/\n\n"));
        assert!(rust.contains("pub struct BasicsJava {}\n\nimpl BasicsJava {"));
        assert!(rust.ends_with("fn main() {\n    BasicsJava::main();\n}\n"));
        let rust = translate("class Helper { static int value() { return 7; } static int call() { return value(); } }").unwrap();
        assert!(rust.starts_with("struct Helper {}\n\nimpl Helper {"));
        assert!(rust.contains("Self::value()"));
        assert!(!rust.contains("fn main()"));
    }

    #[test]
    fn generated_code_is_formatted() {
        let source = translate(include_str!("../test_java_code/BasicsJava.java")).unwrap();
        let formatted = format_rust(&source).unwrap();
        assert!(formatted.starts_with("// test_java_code/\n\n"));
        assert!(formatted.contains("pub struct BasicsJava {}"));
        assert!(formatted.contains("    fn main() {\n        let args:"));
        assert!(formatted.contains("\n        println!"));
        assert_eq!(format_rust(&formatted).unwrap(), formatted);
    }

    #[test]
    fn comments_are_preserved_in_order_and_compile() {
        let java = r#"// file comment
            package com.test;
            /* class comment */
            class Test {
                // method comment
                static void main(String[] args) {
                    // before instruction
                    int x = 1 /* expression comment */ + 2;
                    System.out.println(x); // trailing comment
                    /* block end */
                }
                // impl end
            }
            // file end
        "#;
        let rust = format_rust(&translate(java).unwrap()).unwrap();
        let mut previous = 0;
        for comment in [
            "// file comment",
            "/* class comment */",
            "// method comment",
            "// before instruction",
            "/* expression comment */",
            "// trailing comment",
            "/* block end */",
            "// impl end",
            "// file end",
        ] {
            let index = rust
                .find(comment)
                .unwrap_or_else(|| panic!("missing {comment}: {rust}"));
            assert!(index >= previous);
            previous = index;
        }
        assert!(rust.find("// method comment").unwrap() < rust.find("fn main()").unwrap());
        assert_eq!(execute(java), "3\n");
    }

    #[test]
    fn package_becomes_path_comment() {
        let rust = translate("package com.admerpro.test; public class Test {}").unwrap();
        assert!(rust.starts_with("// com/admerpro/test/\n\npub struct Test {}"));
        let rust = translate("class Test {}").unwrap();
        assert!(rust.starts_with("struct Test {}"));
    }

    #[test]
    fn variables_example_compiles_and_prints_expected_values() {
        assert_eq!(
            execute(include_str!("../test_java_code/Variables.java")),
            concat!(
                "10\na = 10\nb = -3\nenabled = true\nname = Rust\ncopy = Rust\n",
                "a = 10, b = -3\nsum = 7\na = {} 10\n",
                "a = 12\nb = 24\nenabled = false\nname = Rust!\ncopy = Rust\n",
            )
        );
    }

    #[test]
    fn original_example_compiles_and_runs() {
        assert_eq!(
            execute(include_str!("../test_java_code/BasicsJava.java")),
            "Hello World!\n"
        );
    }
    #[test]
    fn expressions_scopes_methods_and_control_flow() {
        assert_eq!(
            execute(
                r#"
            public class Example {
                public static void main(String[] args) {
                    int n = twice(2);
                    String text = "result: ";
                    String copy = text;
                    text += n;
                    System.out.println(text);
                    System.out.println(copy + (1 + 2));
                    while (n > 0) {
                        if (n % 2 == 0) System.out.print(n); else System.out.print(".");
                        n--;
                    }
                    System.out.println();
                    { int n = 9; System.out.println(n); }
                    System.out.println(n);
                    boolean ok = true && !false;
                    System.out.println(ok);
                }
                private static int twice(int x) { return x * 2; }
            }
        "#
            ),
            "result: 4\nresult: 3\n4.2.\n9\n0\ntrue\n"
        );
    }
    #[test]
    fn comments_literals_and_left_associative_concatenation() {
        assert_eq!(
            execute(
                r#"
            /* comment */ class Example {
                public static void main(String[] args) {
                    // punctuation inside strings stays untouched
                    System.out.println("{ hello // world }\n\"ok\"");
                    System.out.println(1 + 2 + "x" + 3 + 4);
                }
            }
        "#
            ),
            "{ hello // world }\n\"ok\"\n3x34\n"
        );
    }
    #[test]
    fn unsupported_and_malformed_input_is_rejected() {
        for java in [
            "class A { int field = 1; }",
            "class A { public void method() {} }",
            "class A { static void main(String[] args) { for (;;) {} } }",
            "class A { static void main(String[] args) { System.out.println(missing); } }",
            "class A { static void main(String[] args) {",
            "class A {} class B {}",
            "/* unclosed",
            "class A { static String x() { return \"unclosed; } }",
        ] {
            assert!(translate(java).is_err(), "accepted: {java}");
        }
    }
}
