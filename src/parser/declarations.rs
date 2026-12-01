use std::collections::HashMap;

use super::{ClassHeader, Parser};
use crate::types::Type;

#[derive(Clone)]
pub(crate) struct MethodInfo {
    pub(crate) result: Type,
    pub(crate) parameters: Vec<Type>,
    pub(crate) private: bool,
    pub(crate) is_main: bool,
}

#[derive(Clone)]
pub(crate) struct ClassInfo {
    pub(crate) package: Vec<String>,
    pub(crate) name: String,
    pub(crate) methods: HashMap<String, MethodInfo>,
}

impl Parser {
    pub(super) fn method_visibility(&mut self) -> bool {
        if self.take("private") {
            true
        } else {
            self.take("public");
            self.take("protected");
            false
        }
    }

    pub(super) fn class_header(&mut self) -> Result<ClassHeader, String> {
        let mut package = Vec::new();
        if self.take("package") {
            package.push(self.name()?);
            while self.take(".") {
                package.push(self.name()?);
            }
            self.expect(";")?;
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
        })
    }

    fn class_info(&mut self) -> Result<ClassInfo, String> {
        let header = self.class_header()?;
        let mut methods = HashMap::new();
        while !self.take("}") {
            let private = self.method_visibility();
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
                        private,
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
            methods,
        })
    }
}

pub(crate) fn inspect_class(source: &str) -> Result<ClassInfo, String> {
    Parser::new(source)?.class_info()
}
