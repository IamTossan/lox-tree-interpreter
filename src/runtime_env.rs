use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{
    globals::NativeFunction,
    interpreter::{Function, Literal},
};

#[derive(Clone, Debug)]
pub struct RuntimeEnv {
    env: HashMap<String, Literal>,
    parent: Option<Rc<RefCell<RuntimeEnv>>>,
}

impl RuntimeEnv {
    pub fn new() -> Self {
        let mut globals = HashMap::new();
        globals.insert(
            "clock".to_string(),
            Literal::Function(Function::Native(NativeFunction::Clock)),
        );
        Self {
            env: globals,
            parent: None,
        }
    }

    pub fn add_scope(parent: Rc<RefCell<RuntimeEnv>>) -> Self {
        Self {
            env: HashMap::new(),
            parent: Some(parent),
        }
    }

    pub fn get(&self, name: &str) -> Option<(Literal, usize)> {
        self.get_with_depth(name, 0)
    }

    pub fn get_at(&self, distance: usize, name: &str) -> Option<Literal> {
        match distance {
            0 => {
                if let Some(lit) = self.env.get(name) {
                    return Some(lit.to_owned());
                } else {
                    None
                }
            }
            d => {
                if let Some(parent) = &self.parent {
                    parent.borrow().get_at(d - 1, name)
                } else {
                    None
                }
            }
        }
    }

    pub fn get_with_depth(&self, name: &str, depth: usize) -> Option<(Literal, usize)> {
        if let Some(lit) = self.env.get(name) {
            return Some((lit.to_owned(), depth));
        }

        if let Some(parent) = &self.parent {
            parent.borrow().get_with_depth(name, depth + 1)
        } else {
            None
        }
    }

    pub fn set(&mut self, name: String, value: Literal) {
        self.env.insert(name, value);
    }

    pub fn assign(&mut self, name: &str, value: Literal) -> Result<(), String> {
        if let Some((_, depth)) = self.get(name) {
            return Ok(self.assign_with_depth(depth, name, value)?);
        }

        Err(format!("Undefined variable '{}'.", name))
    }

    fn assign_with_depth(
        &mut self,
        depth: usize,
        name: &str,
        value: Literal,
    ) -> Result<(), String> {
        if depth == 0 {
            if let Some(v) = self.env.get_mut(name) {
                *v = value;
                return Ok(());
            }
        } else if let Some(parent) = &self.parent {
            return parent
                .borrow_mut()
                .assign_with_depth(depth - 1, name, value);
        }

        Err(format!("Undefined variable '{}'.", name))
    }
}
