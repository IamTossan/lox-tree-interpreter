use std::fmt::Display;

use crate::{
    globals::NativeFunction,
    lexer::{Token, TokenType},
    runtime_env::RuntimeEnv,
};

pub enum Right {
    Return(Option<Literal>),
    Error(String),
}
fn error(msg: String) -> InterpreterResult {
    Err(Right::Error(msg))
}
pub type InterpreterResult = Result<Literal, Right>;

#[derive(Debug, PartialEq, Clone)]
pub struct UserFunction(pub Token, pub Vec<Token>, pub Box<Stmt>);

impl Display for UserFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0.lexeme)
    }
}

impl UserFunction {
    pub fn call(&self, env: &mut RuntimeEnv, args: Vec<Literal>) -> InterpreterResult {
        if args.len() != self.1.len() {
            return error(format!(
                "expected {} arguments but got {}",
                self.1.len(),
                args.len()
            ));
        }
        let mut local_env = env.fork();
        for (param, arg) in self.1.iter().zip(args) {
            local_env.set(param.lexeme.clone(), arg.clone());
        }
        self.2.eval(&mut local_env)?;
        Ok(Literal::Nil)
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Function {
    Native(NativeFunction),
    UserDefined(UserFunction),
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
    pub fn call(&self, env: &mut RuntimeEnv, args: Vec<Literal>) -> InterpreterResult {
        match self {
            Function::Native(func) => func.call(env, args),
            Function::UserDefined(func) => func.call(env, args),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    Function(Function),
}

impl Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Literal::Number(n) => write!(f, "{}", n),
            Literal::String(s) => write!(f, "\"{}\"", s),
            Literal::Boolean(b) => write!(f, "{}", b),
            Literal::Nil => write!(f, "nil"),
            Literal::Function(fun) => write!(f, "{}", fun),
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
        }
    }
    pub fn call(&self, env: &mut RuntimeEnv, args: Vec<Literal>) -> InterpreterResult {
        match self {
            Literal::Function(f) => return f.call(env, args),
            _ => error("Cannot call non-function value".to_string()),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Stmt {
    Expression(Box<Expr>),
    Print(Box<Expr>),
    Var(Token, Option<Box<Expr>>),
    Block(Vec<Stmt>),
    If(Box<Expr>, Box<Stmt>, Option<Box<Stmt>>),
    While(Box<Expr>, Box<Stmt>),
    Function(Function),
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
            Self::Return(Some(expr)) => write!(f, "return {}", expr),
            Self::Return(None) => write!(f, "return"),
        }
    }
}

impl Stmt {
    pub fn eval(&self, env: &mut RuntimeEnv) -> InterpreterResult {
        match self {
            Stmt::Expression(expr) => expr.eval(env),
            Stmt::Print(expr) => {
                let value = expr.eval(env)?;
                println!("{}", value);
                Ok(value)
            }
            Stmt::Var(name, expr) => {
                let value = match expr {
                    Some(expr) => expr.eval(env)?,
                    None => Literal::Nil,
                };
                env.set(name.lexeme.clone(), value);
                Ok(Literal::Nil)
            }
            Stmt::Block(stmts) => {
                env.add_scope();
                let mut res: InterpreterResult = Ok(Literal::Nil);
                for stmt in stmts.iter() {
                    match stmt.eval(env) {
                        Ok(_) => (),
                        err => {
                            res = err;
                            break;
                        }
                    }
                }
                env.remove_scope();
                res
            }
            Stmt::If(condition, then_branch, else_branch) => {
                let condition = condition.eval(env)?;
                if condition.is_truthy() {
                    then_branch.eval(env)?;
                } else if let Some(else_branch) = else_branch {
                    else_branch.eval(env)?;
                }
                Ok(Literal::Nil)
            }
            Stmt::While(condition, body) => {
                while condition.eval(env)?.is_truthy() {
                    body.eval(env)?;
                }
                Ok(Literal::Nil)
            }
            Self::Function(func @ Function::UserDefined(UserFunction(name, _, _))) => {
                env.set(name.lexeme.clone(), Literal::Function(func.clone()));
                Ok(Literal::Nil)
            }
            Self::Function(Function::Native(_)) => Ok(Literal::Nil),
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

#[derive(Debug, PartialEq, Clone)]
pub enum Expr {
    Binary(Box<Expr>, Token, Box<Expr>),
    Unary(Token, Box<Expr>),
    Grouping(Box<Expr>),
    Literal(Literal),
    Var(Token),
    Assign(Token, Box<Expr>),
    Logical(Box<Expr>, Token, Box<Expr>),
    Call(Box<Expr>, Vec<Box<Expr>>),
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
        }
    }
}

impl Expr {
    pub fn eval(&self, env: &mut RuntimeEnv) -> InterpreterResult {
        match self {
            Expr::Binary(left, op, right) => {
                let left = left.eval(env)?;
                let right = right.eval(env)?;

                match op.kind {
                    TokenType::Plus => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l + r)),
                        (Literal::String(l), Literal::String(r)) => {
                            Ok(Literal::String(format!("{}{}", l, r)))
                        }
                        (l, r) => error(format!("could not add {l} and {r}")),
                    },
                    TokenType::Minus => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l - r)),
                        (l, r) => error(format!("could not subtract {l} and {r}")),
                    },
                    TokenType::Star => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l * r)),
                        (l, r) => error(format!("could not multiply {l} and {r}")),
                    },
                    TokenType::Slash => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l / r)),
                        (l, r) => error(format!("could not divide {l} and {r}")),
                    },
                    TokenType::Less => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l < r)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::LessEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l <= r)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::Greater => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l > r)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::GreaterEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l >= r)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::BangEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::String(l), Literal::String(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Boolean(l), Literal::Boolean(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Nil, Literal::Nil) => Ok(Literal::Boolean(false)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    TokenType::EqualEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::String(l), Literal::String(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::Boolean(l), Literal::Boolean(r)) => Ok(Literal::Boolean(l == r)),
                        (Literal::Nil, Literal::Nil) => Ok(Literal::Boolean(false)),
                        (l, r) => error(format!("could not compare {l} and {r}")),
                    },
                    _ => error(format!("unsupported operator: {op}")),
                }
            }
            Expr::Unary(op, right) => match right.eval(env) {
                Ok(literal) => match op.kind {
                    TokenType::Minus => match literal {
                        Literal::Number(n) => Ok(Literal::Number(-n)),
                        l => error(format!("could not negate {l}")),
                    },
                    TokenType::Bang => match literal {
                        Literal::Number(0.0) => Ok(Literal::Boolean(true)),
                        Literal::Number(_) => Ok(Literal::Boolean(false)),
                        Literal::String(s) if s.is_empty() => Ok(Literal::Boolean(true)),
                        Literal::String(_) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(true) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(false) => Ok(Literal::Boolean(true)),
                        Literal::Nil => Ok(Literal::Boolean(true)),
                        l => error(format!("could not invert {l}")),
                    },
                    _ => error(format!("unsupported operator: {op}")),
                },
                Err(e) => Err(e),
            },
            Expr::Grouping(expr) => expr.eval(env),
            Expr::Literal(l) => Ok(l.clone()),
            Expr::Var(v) => Ok(env.get(&v.lexeme).clone()),
            Expr::Assign(name, value) => {
                let value = value.eval(env)?;
                if let Err(err) = env.assign(name.lexeme.clone(), value.clone()) {
                    return error(format!("could not assign {name}: {err}"));
                }
                Ok(value)
            }
            Expr::Logical(left, operator, right) => {
                let left = left.eval(env)?;

                if left.is_truthy() && operator.kind == TokenType::Or {
                    return Ok(left);
                }
                if !left.is_truthy() && operator.kind == TokenType::And {
                    return Ok(left);
                }
                right.eval(env)
            }
            Expr::Call(callee, args) => {
                let callee = callee.eval(env)?;
                let args: Result<Vec<Literal>, Right> =
                    args.iter().map(|arg| arg.eval(env)).collect();
                match callee.call(env, args?) {
                    Ok(value) => Ok(value),
                    Err(Right::Return(value)) => Ok(value.unwrap_or(Literal::Nil)),
                    err => err,
                }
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
