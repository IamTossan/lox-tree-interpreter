use std::fmt::Display;

use crate::{
    lexer::{Token, TokenType},
    runtime_env::RuntimeEnv,
};

#[derive(Debug, PartialEq, Clone)]
pub enum Literal {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

impl Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Literal::Number(n) => write!(f, "{}", n),
            Literal::String(s) => write!(f, "\"{}\"", s),
            Literal::Boolean(b) => write!(f, "{}", b),
            Literal::Nil => write!(f, "nil"),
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
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Stmt {
    Expression(Box<Expr>),
    Print(Box<Expr>),
    Var(Token, Option<Box<Expr>>),
    Block(Vec<Stmt>),
    If(Box<Expr>, Box<Stmt>, Option<Box<Stmt>>),
    While(Box<Expr>, Box<Stmt>),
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
        }
    }
}

impl Stmt {
    pub fn eval(&self, env: &mut RuntimeEnv) -> Result<(), String> {
        match self {
            Stmt::Expression(expr) => {
                expr.eval(env)?;
                Ok(())
            }
            Stmt::Print(expr) => {
                let value = expr.eval(env)?;
                println!("{}", value);
                Ok(())
            }
            Stmt::Var(name, expr) => {
                let value = match expr {
                    Some(expr) => expr.eval(env)?,
                    None => Literal::Nil,
                };
                env.set(name.lexeme.clone(), value);
                Ok(())
            }
            Stmt::Block(stmts) => {
                env.add_scope();
                for stmt in stmts.iter() {
                    stmt.eval(env)?;
                }
                env.remove_scope();
                Ok(())
            }
            Stmt::If(condition, then_branch, else_branch) => {
                let condition = condition.eval(env)?;
                if condition.is_truthy() {
                    then_branch.eval(env)?;
                } else if let Some(else_branch) = else_branch {
                    else_branch.eval(env)?;
                }
                Ok(())
            }
            Stmt::While(condition, body) => {
                while condition.eval(env)?.is_truthy() {
                    body.eval(env)?;
                }
                Ok(())
            }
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
        }
    }
}

impl Expr {
    pub fn eval(&self, env: &mut RuntimeEnv) -> Result<Literal, String> {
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
                        (l, r) => Err(format!("could not add {l} and {r}")),
                    },
                    TokenType::Minus => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l - r)),
                        (l, r) => Err(format!("could not subtract {l} and {r}")),
                    },
                    TokenType::Star => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l * r)),
                        (l, r) => Err(format!("could not multiply {l} and {r}")),
                    },
                    TokenType::Slash => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Number(l / r)),
                        (l, r) => Err(format!("could not divide {l} and {r}")),
                    },
                    TokenType::Less => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l < r)),
                        (l, r) => Err(format!("could not compare {l} and {r}")),
                    },
                    TokenType::LessEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l <= r)),
                        (l, r) => Err(format!("could not compare {l} and {r}")),
                    },
                    TokenType::Greater => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l > r)),
                        (l, r) => Err(format!("could not compare {l} and {r}")),
                    },
                    TokenType::GreaterEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l >= r)),
                        (l, r) => Err(format!("could not compare {l} and {r}")),
                    },
                    TokenType::BangEqual => match (left, right) {
                        (Literal::Number(l), Literal::Number(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::String(l), Literal::String(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Boolean(l), Literal::Boolean(r)) => Ok(Literal::Boolean(l != r)),
                        (Literal::Nil, Literal::Nil) => Ok(Literal::Boolean(false)),
                        (l, r) => Err(format!("could not compare {l} and {r}")),
                    },
                    _ => Err(format!("unsupported operator: {op}")),
                }
            }
            Expr::Unary(op, right) => match right.eval(env) {
                Ok(literal) => match op.kind {
                    TokenType::Minus => match literal {
                        Literal::Number(n) => Ok(Literal::Number(-n)),
                        l => Err(format!("could not negate {l}")),
                    },
                    TokenType::Bang => match literal {
                        Literal::Number(0.0) => Ok(Literal::Boolean(true)),
                        Literal::Number(_) => Ok(Literal::Boolean(false)),
                        Literal::String(s) if s.is_empty() => Ok(Literal::Boolean(true)),
                        Literal::String(_) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(true) => Ok(Literal::Boolean(false)),
                        Literal::Boolean(false) => Ok(Literal::Boolean(true)),
                        Literal::Nil => Ok(Literal::Boolean(true)),
                    },
                    _ => Err(format!("unsupported operator: {op}")),
                },
                Err(e) => Err(e),
            },
            Expr::Grouping(expr) => expr.eval(env),
            Expr::Literal(l) => Ok(l.clone()),
            Expr::Var(v) => Ok(env.get(&v.lexeme).clone()),
            Expr::Assign(name, value) => {
                let value = value.eval(env)?;
                env.assign(name.lexeme.clone(), value.clone())?;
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
