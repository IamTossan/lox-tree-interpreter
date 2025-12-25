use std::{
    fmt::Display,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    interpreter::{InterpreterResult, Literal},
    runtime_env::RuntimeEnv,
};

#[derive(Debug, PartialEq, Clone)]
pub enum NativeFunction {
    Clock,
}

impl Display for NativeFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl NativeFunction {
    pub fn call(&self, env: &mut RuntimeEnv, args: Vec<Literal>) -> InterpreterResult {
        match self {
            NativeFunction::Clock => {
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                Ok(Literal::Number(now.as_millis() as f64))
            }
        }
    }
}
