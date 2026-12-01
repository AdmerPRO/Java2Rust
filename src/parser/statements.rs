use std::collections::HashMap;

use super::Parser;
use crate::types::Type;

impl Parser {
    pub(super) fn block(&mut self) -> Result<String, String> {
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
    pub(super) fn statement(&mut self) -> Result<String, String> {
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
            return self.if_statement();
        }
        if self.take("while") {
            return self.while_statement();
        }
        if self.take("for") {
            return self.for_statement();
        }
        if self.take("do") {
            return self.do_statement();
        }
        if self.take("break") {
            return self.jump_statement(false);
        }
        if self.take("continue") {
            return self.jump_statement(true);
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
        self.simple_statement(";", true)
    }

    // Used by ordinary statements and the initialization/update clauses of for.
    pub(super) fn simple_statement(
        &mut self,
        end: &str,
        allow_declaration: bool,
    ) -> Result<String, String> {
        if allow_declaration && ["int", "boolean", "String"].contains(&self.peek()) {
            let kind = self.ty()?;
            let name = self.name()?;
            self.expect("=")?;
            let value = self.expr(0)?;
            self.expect(end)?;
            if value.kind != kind {
                return Err(format!("Incompatible initializer type for `{name}`"));
            }
            self.scopes.last_mut().unwrap().insert(name.clone(), kind);
            return Ok(format!("let mut {name}: {} = {};", kind.rust(), value.code));
        }
        if self.peek() == "++" || self.peek() == "--" {
            let increment = self.take("++");
            if !increment {
                self.expect("--")?;
            }
            let name = self.name()?;
            if self.lookup(&name)? != Type::Int {
                return Err("Increment and decrement require an int variable".into());
            }
            self.expect(end)?;
            return Ok(format!("{name} {}= 1;", if increment { "+" } else { "-" }));
        }
        let start = self.pos;
        let name = self.name()?;
        if ["=", "+=", "-=", "++", "--"].contains(&self.peek()) {
            let kind = self.lookup(&name)?;
            let op = self.peek().to_owned();
            self.pos += 1;
            let code = if op == "++" || op == "--" {
                if kind != Type::Int {
                    return Err("Increment and decrement require an int variable".into());
                }
                format!("{name} {}= 1;", if op == "++" { "+" } else { "-" })
            } else {
                let value = self.expr(0)?;
                if op == "+=" && kind == Type::String {
                    format!("{name} = format!(\"{{}}{{}}\", {name}, {});", value.code)
                } else {
                    format!("{name} {op} {};", value.code)
                }
            };
            self.expect(end)?;
            return Ok(code);
        }
        self.pos = start;
        let value = self.expr(0)?;
        self.expect(end)?;
        Ok(format!("{};", value.code))
    }
}
