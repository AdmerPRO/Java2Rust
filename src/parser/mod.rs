mod control_flow;
mod expressions;
mod statements;

use std::collections::HashMap;

use crate::{
    lexer::{Comments, tokenize},
    types::Type,
};

struct LoopContext {
    label: String,
    continue_code: String,
}

struct Parser {
    comments: Comments,
    tokens: Vec<String>,
    pos: usize,
    scopes: Vec<HashMap<String, Type>>,
    methods: HashMap<String, Type>,
    loops: Vec<LoopContext>,
    next_loop: usize,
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
}

pub(crate) fn translate(source: &str) -> Result<String, String> {
    let (tokens, comments) = tokenize(source)?;
    Parser {
        tokens,
        comments,
        pos: 0,
        scopes: Vec::new(),
        methods: HashMap::new(),
        loops: Vec::new(),
        next_loop: 0,
    }
    .program()
}
