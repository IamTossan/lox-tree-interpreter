use std::collections::HashMap;

use crate::ast_printer::Literal;

pub struct RuntimeEnv {
    env: Vec<HashMap<String, Literal>>,
}

impl RuntimeEnv {
    pub fn new() -> Self {
        Self {
            env: vec![HashMap::new()],
        }
    }

    pub fn add_scope(&mut self) {
        self.env.push(HashMap::new());
    }

    pub fn remove_scope(&mut self) {
        self.env.pop();
    }

    pub fn get(&self, name: &str) -> &Literal {
        for scope in self.env.iter().rev() {
            if let Some(lit) = scope.get(name) {
                return lit;
            }
        }
        &Literal::Nil
    }

    pub fn set(&mut self, name: String, value: Literal) {
        self.env.last_mut().unwrap().insert(name, value);
    }

    pub fn assign(&mut self, name: String, value: Literal) -> Result<(), String> {
        for scope in self.env.iter_mut().rev() {
            if let Some(v) = scope.get_mut(&name) {
                *v = value;
                return Ok(());
            }
        }
        Err(format!("Undefined variable '{}'.", name))
    }
}
