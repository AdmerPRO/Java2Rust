use std::collections::HashMap;

use super::{ClassHeader, Parser};
use crate::types::Type;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Visibility {
    Public,
    Package,
    Protected,
    Private,
}

#[derive(Clone)]
pub(crate) struct Import {
    pub(crate) path: Vec<String>,
    pub(crate) wildcard: bool,
    pub(crate) is_static: bool,
}

#[derive(Clone)]
pub(crate) struct MethodInfo {
    pub(crate) result: Type,
    pub(crate) parameters: Vec<Type>,
    pub(crate) visibility: Visibility,
    pub(crate) is_main: bool,
}

#[derive(Clone)]
pub(crate) struct ClassInfo {
    pub(crate) package: Vec<String>,
    pub(crate) name: String,
    pub(crate) public: bool,
    pub(crate) methods: HashMap<String, MethodInfo>,
}

impl Parser {
    pub(super) fn method_visibility(&mut self) -> Visibility {
        if self.take("private") {
            Visibility::Private
        } else if self.take("public") {
            Visibility::Public
        } else if self.take("protected") {
            Visibility::Protected
        } else {
            Visibility::Package
        }
    }

    pub(super) fn package_identifier(&mut self) -> Result<String, String> {
        let name = self.peek().to_owned();
        let mut chars = name.chars();
        if !chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(format!("Expected a package identifier, found `{name}`"));
        }
        self.pos += 1;
        Ok(name)
    }

    pub(super) fn class_header(&mut self) -> Result<ClassHeader, String> {
        let mut package = Vec::new();
        if self.take("package") {
            package.push(self.package_identifier()?);
            while self.take(".") {
                package.push(self.package_identifier()?);
            }
            self.expect(";")?;
        }
        let mut imports = Vec::new();
        while self.take("import") {
            let is_static = self.take("static");
            let mut path = vec![self.package_identifier()?];
            let mut wildcard = false;
            while self.take(".") {
                if self.take("*") {
                    wildcard = true;
                    break;
                }
                path.push(self.package_identifier()?);
            }
            self.expect(";")?;
            imports.push(Import {
                path,
                wildcard,
                is_static,
            });
        }
        let comments = self.comments_here();
        let public = self.take("public");
        self.expect("class")?;
        let name = self.name()?;
        self.expect("{")?;
        let comments = format!("{comments}{}", self.comments_through(self.pos));
        Ok(ClassHeader {
            package,
            name,
            public,
            comments,
            imports,
        })
    }

    fn class_info(&mut self) -> Result<ClassInfo, String> {
        let header = self.class_header()?;
        let mut methods = HashMap::new();
        while !self.take("}") {
            let visibility = self.method_visibility();
            self.expect("static")?;
            let result = self.ty()?;
            let name = self.name()?;
            self.expect("(")?;
            let mut parameters = Vec::new();
            let is_main = name == "main";
            if is_main {
                if result != Type::Void {
                    return Err("main must return void".into());
                }
                self.expect("String")?;
                self.expect("[")?;
                self.expect("]")?;
                self.name()?;
                self.expect(")")?;
            } else if !self.take(")") {
                loop {
                    let kind = self.ty()?;
                    if kind == Type::Void {
                        return Err("A parameter cannot have type void".into());
                    }
                    parameters.push(kind);
                    self.name()?;
                    if self.take(")") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            if methods
                .insert(
                    name.clone(),
                    MethodInfo {
                        result,
                        parameters,
                        visibility,
                        is_main,
                    },
                )
                .is_some()
            {
                return Err(format!(
                    "Duplicate or overloaded method: {}.{name}",
                    header.name
                ));
            }
            // Collect declarations first, so calls can reference later source files.
            self.expect("{")?;
            let mut depth = 1;
            while depth > 0 {
                match self.peek() {
                    "{" => depth += 1,
                    "}" => depth -= 1,
                    "<end of file>" => return Err("Unterminated method body".into()),
                    _ => {}
                }
                self.pos += 1;
            }
        }
        if self.pos != self.tokens.len() {
            return Err("Only one class per source file is supported".into());
        }
        Ok(ClassInfo {
            package: header.package,
            name: header.name,
            public: header.public,
            methods,
        })
    }
}

pub(crate) fn inspect_class(source: &str) -> Result<ClassInfo, String> {
    Parser::new(source)?.class_info()
}
