mod class;
mod function;
mod globals;
mod interpreter;
mod lexer;
mod parser;
mod runtime_env;
mod scopes;

use lexer::Lexer;
use parser::Parser;
use std::{
    cell::RefCell,
    io::{self, Write},
    rc::Rc,
};

use crate::{interpreter::Right, runtime_env::RuntimeEnv, scopes::Scopes};

pub fn run_file(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let f = std::fs::read_to_string(path)?;
    let env = Rc::new(RefCell::new(RuntimeEnv::new()));
    run(&f, env)?;
    Ok(())
}

pub fn run_repl() -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = String::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    print!("> ");
    stdout.flush()?;
    let env = Rc::new(RefCell::new(RuntimeEnv::new()));

    while stdin.read_line(&mut buf)? > 0 {
        let _ = run(&buf, Rc::clone(&env))?;
        buf.clear();

        print!("> ");
        stdout.flush()?;
    }

    println!();
    Ok(())
}

fn run(input: &str, env: Rc<RefCell<RuntimeEnv>>) -> Result<(), Box<dyn std::error::Error>> {
    let (tokens, errors): (Vec<_>, Vec<_>) = Lexer::new(input).partition(|x| x.is_ok());
    // println!("tokens: {:#?}", tokens);
    if !errors.is_empty() {
        for err in errors.into_iter().map(|err| err.unwrap_err()) {
            eprintln!("{err:?}");
        }
    }

    let mut scopes = Scopes::new();
    match Parser::parse(tokens.into_iter().map(|x| x.unwrap()).collect()) {
        Ok(mut ast) => {
            // println!("ast: {:#?}", ast);
            for t in ast.iter_mut() {
                t.resolve(&mut scopes)?;
                let res = t.eval(Rc::clone(&env));
                if let Err(Right::Error(err)) = res {
                    eprintln!("{err:?}");
                }
            }
        }
        Err(err) => eprintln!("{}", err),
    }
    Ok(())
}
