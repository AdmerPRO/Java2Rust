use std::collections::HashMap;

use super::{LoopContext, Parser};
use crate::types::Type;

impl Parser {
    fn boolean_expression(&mut self) -> Result<String, String> {
        let condition = self.expr(0)?;
        if condition.kind != Type::Bool {
            return Err("A control-flow condition must have type boolean".into());
        }
        Ok(condition.code)
    }

    fn condition(&mut self) -> Result<String, String> {
        self.expect("(")?;
        let condition = self.boolean_expression()?;
        self.expect(")")?;
        Ok(condition)
    }

    fn loop_label(&mut self) -> String {
        let label = format!("'java_loop_{}", self.next_loop);
        self.next_loop += 1;
        label
    }

    fn loop_body(&mut self, label: &str, continue_code: String) -> Result<String, String> {
        self.loops.push(LoopContext {
            label: label.to_owned(),
            continue_code,
        });
        let body = self.statement();
        self.loops.pop();
        body
    }

    pub(super) fn if_statement(&mut self) -> Result<String, String> {
        let condition = self.condition()?;
        let body = self.statement()?;
        let mut code = format!("if {condition} {{\n{body}\n}}");
        if self.take("else") {
            code.push_str(&format!(" else {{\n{}\n}}", self.statement()?));
        }
        Ok(code)
    }

    pub(super) fn while_statement(&mut self) -> Result<String, String> {
        let condition = self.condition()?;
        let label = self.loop_label();
        let body = self.loop_body(&label, format!("continue {label};"))?;
        Ok(format!("{label}: while {condition} {{\n{body}\n}}"))
    }

    pub(super) fn for_statement(&mut self) -> Result<String, String> {
        self.expect("(")?;
        // Java's initializer variables are visible only inside this for loop.
        self.scopes.push(HashMap::new());
        let initialization = if self.take(";") {
            String::new()
        } else {
            self.simple_statement(";", true)?
        };
        let condition = if self.take(";") {
            "true".to_owned()
        } else {
            let condition = self.boolean_expression()?;
            self.expect(";")?;
            condition
        };
        let update = if self.take(")") {
            String::new()
        } else {
            self.simple_statement(")", false)?
        };
        let label = self.loop_label();
        let body_label = format!("{label}_body");
        // A continue leaves the body block and still executes the update clause.
        let body = self.loop_body(&label, format!("break {body_label};"))?;
        self.scopes.pop();
        Ok(format!(
            "{{\n{initialization}\n{label}: while {condition} {{\n{body_label}: {{\n{body}\n}}\n{update}\n}}\n}}"
        ))
    }

    pub(super) fn do_statement(&mut self) -> Result<String, String> {
        let label = self.loop_label();
        let body_label = format!("{label}_body");
        // A continue must reach the trailing condition, not restart immediately.
        let body = self.loop_body(&label, format!("break {body_label};"))?;
        self.expect("while")?;
        let condition = self.condition()?;
        self.expect(";")?;
        Ok(format!(
            "{label}: loop {{\n{body_label}: {{\n{body}\n}}\nif !({condition}) {{ break {label}; }}\n}}"
        ))
    }

    pub(super) fn jump_statement(&mut self, is_continue: bool) -> Result<String, String> {
        self.expect(";")?;
        let context = self
            .loops
            .last()
            .ok_or("break and continue require an enclosing loop")?;
        if is_continue {
            Ok(context.continue_code.clone())
        } else {
            Ok(format!("break {};", context.label))
        }
    }
}
