use std::{env, io::Bytes, process::exit, str::Bytes};

fn runFile(path: &str) {
    run(String::from(bytes));
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        println!("Usage: jlox [script]");
        exit(64);
    } else if args.len() == 1 {
        runFile(&args[0].to_string());
    } else {
        runPrompt();
    }
    dbg!(args);
}
