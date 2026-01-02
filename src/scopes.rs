use std::collections::HashMap;

use crate::{
    function::UserFunction,
    interpreter::Expr,
    lexer::{Token, TokenType},
};

pub struct Scopes {
    scopes: Vec<HashMap<String, bool>>,
    function_scopes: Vec<FunctionType>,
    class_scope: ClassType,
}

pub enum FunctionType {
    Function,
    Method,
    Init,
}

pub enum ClassType {
    None,
    Class,
    Subclass,
}

impl Scopes {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            function_scopes: vec![],
            class_scope: ClassType::None,
        }
    }

    pub fn add_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn remove_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn add_class_scope(&mut self, class_type: ClassType) {
        self.class_scope = class_type;
    }

    pub fn remove_class_scope(&mut self) {
        self.class_scope = ClassType::None;
    }

    pub fn declare(&mut self, name: &str) -> Result<(), String> {
        let current_scope = self.scopes.last_mut().unwrap();
        if current_scope.contains_key(name) {
            Err(format!("Variable '{}' is already declared", name))
        } else {
            current_scope.insert(name.to_string(), false);
            Ok(())
        }
    }

    pub fn define(&mut self, name: &str) {
        let current_scope = self.scopes.last_mut().unwrap();
        current_scope.insert(name.to_string(), true);
    }

    pub fn has_uninitialized(&self, name: &str) -> bool {
        match self.scopes.last().unwrap().get_key_value(name) {
            Some((_, &false)) => true,
            _ => false,
        }
    }

    pub fn resolve_local(&self, name: &mut Token) -> Result<(), String> {
        self.resolve_local_with_depth(0, name)
    }

    fn resolve_local_with_depth(&self, depth: usize, name: &mut Token) -> Result<(), String> {
        if let Some(_) = self.scopes[self.scopes.len() - 1 - depth].get(&name.lexeme) {
            name.distance = Some(depth);
            Ok(())
        } else if depth >= self.scopes.len() - 1 {
            Ok(())
        } else {
            self.resolve_local_with_depth(depth + 1, name)
        }
    }

    pub fn resolve_function(
        &mut self,
        func: &mut UserFunction,
        kind: FunctionType,
    ) -> Result<(), String> {
        match func.is_init {
            true => self.function_scopes.push(FunctionType::Init),
            false => self.function_scopes.push(kind),
        }
        self.add_scope();
        for param in func.params.iter() {
            self.declare(&param.lexeme)?;
            self.define(&param.lexeme);
        }
        func.body.resolve(self)?;
        self.remove_scope();
        Ok(())
    }

    pub fn resolve_return(&self, expr: &mut Option<Box<Expr>>) -> Result<(), String> {
        match self.function_scopes.last() {
            Some(FunctionType::Function) => Ok(()),
            Some(FunctionType::Init) => match expr {
                Some(v) => match **v {
                    Expr::This(_) => Ok(()),
                    _ => Err("Cannot return a value from initializer".to_string()),
                },
                _ => Ok(()),
            },
            _ => Err("Cannot return from non-function scope".to_string()),
        }
    }

    pub fn resolve_self(&self) -> Result<(), String> {
        match self.class_scope {
            ClassType::None => Err("Cannot use 'this' outside of a class".to_string()),
            _ => Ok(()),
        }
    }

    pub fn resolve_super(&self, name: &mut Token) -> Result<(), String> {
        match self.class_scope {
            ClassType::None => Err("Cannot use 'super' outside of a class".to_string()),
            ClassType::Class => Err("Cannot use 'super' in a class with no superclass".to_string()),
            ClassType::Subclass => self.resolve_local(name),
        }
    }
}
