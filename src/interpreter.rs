use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use crate::{
    class::{Class, Object},
    function::{Function, UserFunction},
    lexer::{Token, TokenType},
    runtime_env::RuntimeEnv,
    scopes::{ClassType, FunctionType, Scopes},
};

pub enum Right {
    Return(Option<Literal>),
    Error(String),
}
impl Right {
    pub fn error(msg: String) -> InterpreterResult {
        Err(Right::Error(msg))
    }
}
pub type InterpreterResult = Result<Literal, Right>;

#[derive(Debug, PartialEq, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    Function(Function),
    Object(Object),
}

impl Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Literal::Number(n) => write!(f, "{}", n),
            Literal::String(s) => write!(f, "\"{}\"", s),
            Literal::Boolean(b) => write!(f, "{}", b),
            Literal::Nil => write!(f, "nil"),
            Literal::Function(fun) => write!(f, "{}", fun),
            Literal::Object(obj) => write!(f, "{}", obj),
        }
    }
}

impl Literal {
    pub fn is_truthy(&self) -> bool {
        match self {
            Literal::Number(n) => *n != 0.0,
            Literal::String(s) => !s.is_empty(),
            Literal::Boolean(b) => *b,
            Literal::Nil => false,
            Literal::Function(_) => true,
            Literal::Object(_) => true,
        }
    }
    pub fn call(&self, args: Vec<Literal>) -> InterpreterResult {
        match self {
            Literal::Function(f) => f.call(args),
            Literal::Object(Object::Class(obj)) => obj.call(args),
            _ => Right::error("Cannot call non-function value".to_string()),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Stmt {
    Expression(Box<Expr>),
    Print(Box<Expr>),
    Block(Vec<Stmt>),
    If(Box<Expr>, Box<Stmt>, Option<Box<Stmt>>),
    While(Box<Expr>, Box<Stmt>),
    Var(Token, Option<Box<Expr>>),
    Function(Function),
    Class(Token, Option<Box<Expr>>, Vec<Stmt>),
    Return(Option<Box<Expr>>),
}

impl Display for Stmt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Stmt::Expression(expr) => write!(f, "{};", expr),
            Stmt::Print(expr) => write!(f, "print {};", expr),
            Stmt::Var(name, expr) => {
                write!(
                    f,
                    "var {} = {:?};",
                    name.lexeme,
                    expr.clone().or(Some(Box::new(Expr::Literal(Literal::Nil))))
                )
            }
            Self::Block(stmts) => {
                write!(f, "{{\n")?;
                for stmt in stmts {
                    write!(f, "    {}\n", stmt)?;
                }
                write!(f, "}}")
            }
            Self::If(condition, then_branch, else_branch) => {
                write!(f, "if ({}) {{\n", condition)?;
                write!(f, "    {}", then_branch)?;
                if let Some(else_branch) = else_branch {
                    write!(f, "}} else {{\n")?;
                    write!(f, "    {}", else_branch)?;
                }
                write!(f, "}}")
            }
            Self::While(condition, body) => {
                write!(f, "while ({}) {{\n", condition)?;
                write!(f, "    {}", body)?;
                write!(f, "}}")
            }
            Self::Function(fun) => write!(f, "{}", fun),
            Self::Class(name, superclass, methods) => {
                write!(f, "class {}", name)?;
                if let Some(s) = superclass {
                    write!(f, " extends {}", s)?;
                }
                write!(f, " {{\n")?;
                for method in methods {
                    write!(f, "    {}", method)?;
                }
                write!(f, "}}")
            }
            Self::Return(Some(expr)) => write!(f, "return {}", expr),
            Self::Return(None) => write!(f, "return"),
        }
    }
}

impl Stmt {
    pub fn eval(&self, env: Rc<RefCell<RuntimeEnv>>) -> InterpreterResult {
        match self {
            Stmt::Expression(expr) => expr.eval(env),
            Stmt::Print(expr) => {
                let value = expr.eval(env)?;
                println!("{}", value);
                Ok(Literal::Nil)
            }
            Stmt::Var(name, expr) => {
                let value = match expr {
                    Some(expr) => expr.eval(Rc::clone(&env))?,
                    None => Literal::Nil,
                };
                env.borrow_mut().set(name.lexeme.clone(), value);
                Ok(Literal::Nil)
            }
            Stmt::Block(stmts) => {
                let env = Rc::new(RefCell::new(RuntimeEnv::add_scope(env)));
                let mut res: InterpreterResult = Ok(Literal::Nil);
                for stmt in stmts.iter() {
                    match stmt.eval(Rc::clone(&env)) {
                        Ok(_) => (),
                        err => {
                            res = err;
                            break;
                        }
                    }
                }
                res
            }
            Stmt::If(condition, then_branch, else_branch) => {
                let condition = condition.eval(Rc::clone(&env))?;
                if condition.is_truthy() {
                    then_branch.eval(env)?;
                } else if let Some(else_branch) = else_branch {
                    else_branch.eval(env)?;
                }
                Ok(Literal::Nil)
            }
            Stmt::While(condition, body) => {
                while condition.eval(Rc::clone(&env))?.is_truthy() {
                    body.eval(Rc::clone(&env))?;
                }
                Ok(Literal::Nil)
            }
            Self::Function(Function::UserDefined(func @ UserFunction { name, .. })) => {
                let mut func = func.clone();
                func.init_env(Rc::clone(&env));
                env.borrow_mut().set(
                    name.lexeme.clone(),
                    Literal::Function(Function::UserDefined(func)),
                );
                Ok(Literal::Nil)
            }
            Self::Function(Function::Native(_)) => Ok(Literal::Nil),
            Self::Class(name, superclass, methods) => {
                let superclass = match superclass {
                    None => None,
                    Some(superclass) => match superclass.eval(Rc::clone(&env))? {
                        Literal::Object(Object::Class(c)) => {
                            env.borrow_mut().set(
                                "super".to_string(),
                                Literal::Object(Object::Class(c.clone())),
                            );
                            Some(Box::new(c))
                        }
                        _ => return Right::error("Superclass must be a class".to_string()),
                    },
                };

                let mut m = HashMap::new();
                for method in methods {
                    match method {
                        Self::Function(Function::UserDefined(func @ UserFunction { .. })) => {
                            let mut func = func.clone();
                            func.init_env(Rc::clone(&env));
                            m.insert(func.name.lexeme.clone(), func);
                        }
                        _ => unreachable!(),
                    }
                }
                env.borrow_mut().set(
                    name.lexeme.clone(),
                    Literal::Object(Object::Class(Class::new(
                        name.lexeme.clone(),
                        superclass,
                        m,
                    ))),
                );
                Ok(Literal::Nil)
            }
            Self::Return(ret) => match ret {
                Some(expr) => {
                    let ret = expr.eval(env)?;
                    Err(Right::Return(Some(ret)))
                }
                None => Ok(Literal::Nil),
            },
        }
    }
}

impl Stmt {
    pub fn resolve(&mut self, scopes: &mut Scopes) -> Result<(), String> {
        match self {
            Stmt::Block(stmts) => {
                scopes.add_scope();
                for stmt in stmts {
                    stmt.resolve(scopes)?;
                }
                scopes.remove_scope();
                Ok(())
            }
            Self::Var(name, initializer) => {
                scopes.declare(&name.lexeme)?;
                if let Some(initializer) = initializer {
                    initializer.resolve(scopes)?;
                }
                scopes.define(&name.lexeme);
                Ok(())
            }
            Self::Function(Function::UserDefined(func @ UserFunction { .. })) => {
                scopes.declare(&func.name.lexeme)?;
                scopes.define(&func.name.lexeme);
                scopes.resolve_function(func, FunctionType::Function)?;
                Ok(())
            }
            Self::Function(_) => Ok(()),
            Self::Class(name, superclass, methods) => {
                scopes.declare(&name.lexeme)?;
                scopes.define(&name.lexeme);
                if superclass.is_some() {
                    scopes.add_scope();
                    scopes.declare("super")?;
                    scopes.define("super");

                    let superclass_copy = superclass.clone().unwrap();
                    match *superclass_copy {
                        Expr::Var(var) => {
                            if var.lexeme == name.lexeme {
                                return Err("A class cannot inherit from itself".to_string());
                            }
                        }
                        _ => unreachable!(),
                    }
                    superclass.clone().unwrap().resolve(scopes)?;
                }

                scopes.add_scope();
                match superclass {
                    Some(_) => scopes.add_class_scope(ClassType::Subclass),
                    None => scopes.add_class_scope(ClassType::Class),
                }

                scopes.declare("this")?;
                scopes.define("this");

                for method in methods {
                    match method {
                        Self::Function(Function::UserDefined(func @ UserFunction { .. })) => {
                            scopes.resolve_function(func, FunctionType::Method)?;
                        }
                        _ => unreachable!(),
                    }
                }

                scopes.remove_class_scope();
                scopes.remove_scope();
                if superclass.is_some() {
                    scopes.remove_scope();
                }
                Ok(())
            }
            Self::Expression(expr) => Ok(expr.resolve(scopes)?),
            Self::Print(expr) => Ok(expr.resolve(scopes)?),
            Self::If(cond, then_branch, else_branch) => {
                cond.resolve(scopes)?;
                then_branch.resolve(scopes)?;
                if let Some(else_branch) = else_branch {
                    else_branch.resolve(scopes)?;
                }
                Ok(())
            }
            Self::Return(expr) => {
                if let Some(expr) = expr {
                    expr.resolve(scopes)?;
                }
                scopes.resolve_return(expr)?;

                Ok(())
            }
            Self::While(cond, body) => {
                cond.resolve(scopes)?;
                body.resolve(scopes)?;
                Ok(())
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expr {
    Binary(Box<Expr>, Token, Box<Expr>),
    Logical(Box<Expr>, Token, Box<Expr>),
    Unary(Token, Box<Expr>),
    Grouping(Box<Expr>),
    Literal(Literal),
    Var(Token),
    Assign(Token, Box<Expr>),
    Get(Box<Expr>, Token),
    Set(Box<Expr>, Token, Box<Expr>),
    Call(Box<Expr>, Vec<Box<Expr>>),
    This(Token),
    Super(Token, Token),
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Expr::Binary(left, op, right) => write!(f, "({} {} {})", op.lexeme, left, right),
            Expr::Unary(op, right) => write!(f, "({} {})", op.lexeme, right),
            Expr::Grouping(expr) => write!(f, "(group {})", expr),
            Expr::Literal(l) => write!(f, "{}", l),
            Expr::Var(name) => write!(f, "{}", name.lexeme),
            Expr::Assign(name, value) => write!(f, "{} = {}", name.lexeme, value),
            Expr::Logical(left, op, right) => write!(f, "({} {} {})", op.lexeme, left, right),
            Expr::Call(callee, args) => {
                let args_str = args
                    .iter()
                    .map(|arg| arg.to_string())
                    .collect::<Vec<String>>()
                    .join(", ");
                write!(f, "{}({})", callee, args_str)
            }
            Expr::Get(object, name) => write!(f, "{}.{}", object, name.lexeme),
            Expr::Set(object, name, value) => write!(f, "{}.{} = {}", object, name.lexeme, value),
            Expr::This(_) => write!(f, "this"),
            Expr::Super(_, method) => write!(f, "super.{}", method.lexeme),
        }
    }
}

impl Expr {
    pub fn eval(&self, env: Rc<RefCell<RuntimeEnv>>) -> InterpreterResult {
        match self {
            Expr::Binary(left, op, right) => {
                let left = left.eval(Rc::clone(&env))?;
                let right = right.eval(Rc::clone(&env))?;

                match op.kind {
                    TokenType::Plus => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l + r)),
                        (Literal::String(l), Literal::String(r)) => {
                            Ok(Literal::String(format!("{}{}", l, r)))
                        }
                        (l, r) => Right::error(format!("could not add {l} and {r}")),
                    },
                    TokenType::Minus => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l - r)),
                        (l, r) => Right::error(format!("could not subtract {l} and {r}")),
                    },
                    TokenType::Star => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l * r)),
                        (l, r) => Right::error(format!("could not multiply {l} and {r}")),
                    },
                    TokenType::Slash => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l / r)),
                        (l, r) => Right::error(format!("could not divide {l} and {r}")),
                    },
                    TokenType::Less => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l < r)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::LessEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l <= r)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::Greater => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l > r)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::GreaterEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l >= r)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::BangEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::String(l), Literal::String(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Boolean(l), Literal::Boolean(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Nil, Literal::Nil) => Ok(Literal::Boolean(false)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::EqualEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::String(l), Literal::String(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::Boolean(l), Literal::Boolean(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::Nil, Literal::Nil) => Ok(Literal::Boolean(false)),
                        (l, r) => Right::error(format!("could not compare {l} and {r}")),
                    },
                    _ => Right::error(format!("unsupported operator: {op}")),
                }
            }
            Expr::Unary(op, right) => match right.eval(env) {
                Ok(literal) => match op.kind {
                    TokenType::Minus => match literal {
                        Literal::Number(n) => Ok(Literal::Number(-n)),
                        l => Right::error(format!("could not negate {l}")),
                    },
                    TokenType::Bang => match literal {
                        Literal::Number(0.0) => Ok(Literal::Boolean(true)),
                        Literal::Number(_) => Ok(Literal::Boolean(false)),
                        Literal::String(s) if s.is_empty() => Ok(Literal::Boolean(true)),
                        Literal::String(_) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(true) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(false) => Ok(Literal::Boolean(true)),
                        Literal::Nil => Ok(Literal::Boolean(true)),
                        l => Right::error(format!("could not invert {l}")),
                    },
                    _ => Right::error(format!("unsupported operator: {op}")),
                },
                Err(e) => Err(e),
            },
            Expr::Grouping(expr) => expr.eval(env),
            Expr::Literal(l) => Ok(l.clone()),
            Expr::Var(v) => {
                let val = match v.distance {
                    Some(d) => env.borrow().get_at(d, &v.lexeme),
                    None => env.borrow().get(&v.lexeme).map(|(v, _)| v),
                };
                match val {
                    Some(val) => Ok(val),
                    None => Right::error(format!("undefined variable: {v}")),
                }
            }
            Expr::Assign(name, value) => {
                let val = value.eval(Rc::clone(&env))?;
                if let Err(err) = env.borrow_mut().assign(&name.lexeme, val.clone()) {
                    return Right::error(format!("could not assign {name}: {err}"));
                }
                Ok(val)
            }
            Expr::Logical(left, operator, right) => {
                let left = left.eval(Rc::clone(&env))?;

                if left.is_truthy() && operator.kind == TokenType::Or {
                    return Ok(left);
                }
                if !left.is_truthy() && operator.kind == TokenType::And {
                    return Ok(left);
                }
                right.eval(env)
            }
            Expr::Call(callee, args) => {
                let callee = callee.eval(Rc::clone(&env))?;

                let args: Result<Vec<Literal>, Right> =
                    args.iter().map(|arg| arg.eval(Rc::clone(&env))).collect();

                match callee.call(args?) {
                    Ok(value) => Ok(value),
                    Err(Right::Return(Some(value))) => Ok(value),
                    Err(Right::Return(_)) => Ok(Literal::Nil),
                    err => err,
                }
            }
            Expr::Get(object, name) => {
                let object = object.eval(Rc::clone(&env))?;

                match object {
                    Literal::Object(Object::Instance(instance)) => {
                        instance.as_ref().borrow().get(&name.lexeme)
                    }
                    _ => Right::error(format!("cannot get property {name} on {object}")),
                }
            }
            Expr::Set(object, name, value) => {
                let mut object = object.eval(Rc::clone(&env))?;

                match object {
                    Literal::Object(Object::Instance(ref mut instance)) => {
                        let value = value.eval(Rc::clone(&env))?;
                        instance.as_ref().borrow_mut().set(&name.lexeme, value)
                    }
                    _ => Right::error(format!("cannot set property {name} on {object}")),
                }
            }
            Expr::This(_) => match env.borrow().get("this") {
                Some((t, _)) => Ok(t.clone()),
                None => Right::error("no 'this' in scope".to_string()),
            },
            Expr::Super(_t, method) => match env.borrow().get("super") {
                Some((Literal::Object(Object::Class(t)), distance)) => {
                    if let Some(Literal::Object(Object::Instance(obj))) =
                        env.borrow().get_at(distance - 1, "this")
                    {
                        match t.find_method(&method.lexeme).map(|f| f.bind(obj)) {
                            Some(method) => Ok(Literal::Function(Function::UserDefined(method))),
                            None => Right::error(format!("undefined property {method}")),
                        }
                    } else {
                        Right::error("no 'this' in scope".to_string())
                    }
                }
                Some(_) | None => Right::error("no 'super' in scope".to_string()),
            },
        }
    }
}

impl Expr {
    pub fn resolve(&mut self, scopes: &Scopes) -> Result<(), String> {
        match self {
            Expr::Var(v) => {
                if scopes.has_uninitialized(&v.lexeme) {
                    Err(format!(
                        "Cannot read local variable '{}' in its own initializer",
                        v.lexeme
                    ))
                } else {
                    scopes.resolve_local(v)?;
                    Ok(())
                }
            }
            Expr::Assign(name, value) => {
                value.resolve(scopes)?;
                scopes.resolve_local(name)?;
                Ok(())
            }
            Expr::Binary(left, _, right) => {
                left.resolve(scopes)?;
                right.resolve(scopes)?;
                Ok(())
            }
            Expr::Call(callee, params) => {
                callee.resolve(scopes)?;
                for param in params {
                    param.resolve(scopes)?;
                }
                Ok(())
            }
            Expr::Grouping(expr) => expr.resolve(scopes),
            Expr::Literal(_) => Ok(()),
            Expr::Unary(_, expr) => expr.resolve(scopes),
            Expr::Logical(left, _, right) => {
                left.resolve(scopes)?;
                right.resolve(scopes)?;
                Ok(())
            }
            Expr::Get(object, name) => {
                object.resolve(scopes)?;
                Ok(())
            }
            Expr::Set(object, name, value) => {
                value.resolve(scopes)?;
                object.resolve(scopes)?;

                Ok(())
            }
            Expr::This(t) => {
                scopes.resolve_self()?;
                scopes.resolve_local(t)?;
                Ok(())
            }
            Expr::Super(t, _) => {
                scopes.resolve_super(t)?;
                Ok(())
            }
        }
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_ast_printer() {
        let expression = Expr::Binary(
            Box::new(Expr::Unary(
                Token::new(TokenType::Minus, "-".to_string(), 1),
                Box::new(Expr::Literal(Literal::Number(123.0))),
            )),
            Token::new(TokenType::Star, "*".to_string(), 1),
            Box::new(Expr::Grouping(Box::new(Expr::Literal(Literal::Number(
                45.67,
            ))))),
        );

        assert_eq!(expression.to_string(), "(* (- 123) (group 45.67))")
    }
}
