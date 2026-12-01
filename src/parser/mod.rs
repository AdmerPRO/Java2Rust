mod control_flow;
mod declarations;
mod expressions;
mod resolution;
mod statements;

use std::collections::HashMap;

use crate::{
    lexer::{Comments, tokenize},
    types::Type,
};

use crate::names::qualified_name;
use declarations::Import;
pub(crate) use declarations::{ClassInfo, Visibility, inspect_class};
pub(crate) type ProjectClasses = HashMap<String, ClassInfo>;

struct ClassHeader {
    package: Vec<String>,
    name: String,
    public: bool,
    comments: String,
    imports: Vec<Import>,
}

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
    project_classes: Option<ProjectClasses>,
    current_class: String,
    current_package: Vec<String>,
    imports: Vec<Import>,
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
        let header = self.class_header()?;
        let package_header = if header.package.is_empty() {
            String::new()
        } else {
            format!("// {}/\n\n", header.package.join("/"))
        };
        self.current_class = qualified_name(&header.package, &header.name);
        self.current_package = header.package.clone();
        self.imports = header.imports;
        if self.project_classes.is_some() {
            self.validate_imports()?;
        } else if !self.imports.is_empty() {
            return Err("Imports require project mode (--project)".into());
        }
        let public = header.public;
        let class_name = header.name;
        let class_comments = header.comments;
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
        let visibility = if self.project_classes.is_some() {
            "pub(crate) "
        } else if public {
            "pub "
        } else {
            ""
        };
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
            let visibility = self.method_visibility();
            let method_visibility =
                if self.project_classes.is_some() && visibility != Visibility::Private {
                    "pub(crate) "
                } else {
                    ""
                };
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
                    "{method_visibility}fn main() {{\n{}\n{}\n}}\n",
                    params.join("\n"),
                    body
                ));
            } else {
                output.push_str(&format!(
                    "{method_visibility}fn {name}({}) -> {} {{\n{body}\n}}\n",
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
        if has_main && self.project_classes.is_none() {
            output.push_str(&format!("\nfn main() {{\n    {class_name}::main();\n}}\n"));
        }
        output.push_str(&trailing_comments);
        Ok(output)
    }
}

impl Parser {
    fn new(source: &str) -> Result<Self, String> {
        let (tokens, comments) = tokenize(source)?;
        Ok(Self {
            tokens,
            comments,
            pos: 0,
            scopes: Vec::new(),
            methods: HashMap::new(),
            loops: Vec::new(),
            next_loop: 0,
            project_classes: None,
            current_class: String::new(),
            current_package: Vec::new(),
            imports: Vec::new(),
        })
    }
}

pub(crate) fn translate(source: &str) -> Result<String, String> {
    Parser::new(source)?.program()
}

pub(crate) fn translate_project_class(
    source: &str,
    classes: &ProjectClasses,
) -> Result<String, String> {
    let mut parser = Parser::new(source)?;
    parser.project_classes = Some(classes.clone());
    parser.program()
}
