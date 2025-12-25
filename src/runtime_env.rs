use std::collections::HashMap;

use crate::{
    globals::NativeFunction,
    interpreter::{Function, Literal},
};

#[derive(Clone)]
pub struct RuntimeEnv {
    env: Vec<HashMap<String, Literal>>,
}

impl RuntimeEnv {
    pub fn new() -> Self {
        let mut globals = HashMap::new();
        globals.insert(
            "clock".to_string(),
            Literal::Function(Function::Native(NativeFunction::Clock)),
        );
        Self {
            env: vec![globals, HashMap::new()],
        }
    }

    pub fn fork(&self) -> Self {
        self.clone()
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
