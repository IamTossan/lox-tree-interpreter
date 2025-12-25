mod globals;
mod interpreter;
mod lexer;
mod parser;
mod runtime_env;

use lexer::Lexer;
use parser::Parser;
use std::io::{self, Write};

use crate::{interpreter::Right, runtime_env::RuntimeEnv};

pub fn run_file(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let f = std::fs::read_to_string(path)?;
    let mut env = RuntimeEnv::new();
    run(&f, &mut env)?;
    Ok(())
}

pub fn run_repl() -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = String::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    print!("> ");
    stdout.flush()?;
    let mut env = RuntimeEnv::new();

    while stdin.read_line(&mut buf)? > 0 {
        let _ = run(&buf, &mut env)?;
        buf.clear();

        print!("> ");
        stdout.flush()?;
    }

    println!();
    Ok(())
}

fn run(input: &str, env: &mut RuntimeEnv) -> Result<(), Box<dyn std::error::Error>> {
    let (tokens, errors): (Vec<_>, Vec<_>) = Lexer::new(input).partition(|x| x.is_ok());
    println!("tokens: {:#?}", tokens);
    if !errors.is_empty() {
        for err in errors.into_iter().map(|err| err.unwrap_err()) {
            eprintln!("{err:?}");
        }
    }
    match Parser::parse(tokens.into_iter().map(|x| x.unwrap()).collect()) {
        Ok(ast) => {
            println!("ast: {:#?}", ast);
            for t in ast.iter() {
                println!("{}", t);
                let res = t.eval(env);
                if let Err(Right::Error(err)) = res {
                    eprintln!("{err:?}");
                }
            }
        }
        Err(err) => eprintln!("{}", err),
    }
    Ok(())
}
