use std::{cell::RefCell, fmt::Display, rc::Rc};

use crate::{
    class::Instance,
    globals::NativeFunction,
    interpreter::{InterpreterResult, Literal, Right, Stmt},
    lexer::Token,
    runtime_env::RuntimeEnv,
};

#[derive(Debug, Clone)]
pub struct UserFunction {
    pub name: Token,
    pub params: Vec<Token>,
    pub body: Box<Stmt>,
    pub is_init: bool,
    env: Option<Rc<RefCell<RuntimeEnv>>>,
}

impl Display for UserFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.name.lexeme)
    }
}

impl UserFunction {
    pub fn call(&self, args: Vec<Literal>) -> InterpreterResult {
        if args.len() != self.params.len() {
            return Right::error(format!(
                "expected {} arguments but got {}",
                self.params.len(),
                args.len()
            ));
        }
        if self.env.is_none() {
            return Right::error(format!("Function {} has no env", self.name.lexeme));
        }

        let local_env = Rc::new(RefCell::new(RuntimeEnv::add_scope(Rc::clone(
            &self.env.as_ref().unwrap(),
        ))));

        for (param, arg) in self.params.iter().zip(args) {
            local_env
                .borrow_mut()
                .set(param.lexeme.clone(), arg.clone());
        }
        let res = self.body.eval(Rc::clone(&local_env))?;
        match self.is_init {
            true => Ok(local_env
                .borrow()
                .get("this")
                .expect("could not find this")
                .0),
            false => Ok(res),
        }
    }
}

impl UserFunction {
    pub fn new(name: Token, params: Vec<Token>, body: Stmt) -> Self {
        Self {
            name,
            params,
            body: Box::new(body),
            is_init: false,
            env: None,
        }
    }
    pub fn new_init(name: Token, params: Vec<Token>, body: Stmt) -> Self {
        Self {
            name,
            params,
            body: Box::new(body),
            is_init: true,
            env: None,
        }
    }
    pub fn init_env(&mut self, env: Rc<RefCell<RuntimeEnv>>) {
        self.env = Some(env);
    }
    pub fn bind(&self, instance: Rc<RefCell<Instance>>) -> Self {
        let mut env = RuntimeEnv::add_scope(Rc::clone(&self.env.as_ref().unwrap()));
        env.set(
            "this".to_string(),
            Literal::Object(crate::class::Object::Instance(instance)),
        );
        UserFunction {
            name: self.name.clone(),
            params: self.params.clone(),
            body: self.body.clone(),
            is_init: self.is_init,
            env: Some(Rc::new(RefCell::new(env))),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Function {
    Native(NativeFunction),
    UserDefined(UserFunction),
}
impl PartialEq for Function {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Function::Native(func) => write!(f, "<native fn {}>", func),
            Function::UserDefined(func) => write!(f, "<user fn {}>", func),
        }
    }
}

impl Function {
    pub fn call(&self, args: Vec<Literal>) -> InterpreterResult {
        match self {
            Function::Native(func) => func.call(args),
            Function::UserDefined(func) => func.call(args),
        }
    }
}
