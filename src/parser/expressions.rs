use super::Parser;
use crate::types::{Expr, Type};

impl Parser {
    pub(super) fn expr(&mut self, minimum: u8) -> Result<Expr, String> {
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
            let name = self.package_identifier()?;
            if self.take(".") {
                let mut path = vec![name, self.package_identifier()?];
                while self.take(".") {
                    path.push(self.package_identifier()?);
                }
                let method = path.pop().unwrap();
                self.expect("(")?;
                if self.project_classes.is_none() {
                    return Err("Qualified calls require project mode (--project)".into());
                }
                let class = self.resolve_class(&path.join("."))?;
                self.project_call(&class, &method)?
            } else if self.take("(") {
                if self.project_classes.is_some() {
                    let class = if self.methods.contains_key(&name) {
                        self.current_class.clone()
                    } else {
                        self.resolve_static_method(&name)?
                    };
                    self.project_call(&class, &name)?
                } else {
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

    fn project_call(&mut self, class: &str, method: &str) -> Result<Expr, String> {
        let info = self.project_method(class, method)?;
        if info.is_main {
            return Err("Calling another main method is not supported".into());
        }
        let mut arguments = Vec::new();
        if !self.take(")") {
            loop {
                let argument = self.expr(0)?;
                if info.parameters.get(arguments.len()) != Some(&argument.kind) {
                    return Err(format!("Incompatible argument for {class}.{method}"));
                }
                arguments.push(argument.code);
                if self.take(")") {
                    break;
                }
                self.expect(",")?;
            }
        }
        if arguments.len() != info.parameters.len() {
            return Err(format!("Wrong number of arguments for {class}.{method}"));
        }
        let owner = self.project_class(class)?;
        let path = if class == self.current_class {
            "Self".to_owned()
        } else {
            crate::names::rust_class_path(&owner.package, &owner.name)
        };
        Ok(Expr {
            code: format!("{path}::{method}({})", arguments.join(", ")),
            kind: info.result,
        })
    }
}
