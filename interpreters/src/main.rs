use std::{
    env, fs,
    io::{self, BufRead, Write},
    process::exit,
};
mod scanner;

fn run(source: &str) {
    // TODO: Implement token and scanner later
    for token in source.split_whitespace() {
        println!("{}", token);
    }
}

fn error(line: usize, message: &str) {
    println!("[line {}] Error{}: {}", line, "", message);
}

fn run_file(path: &str) {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("File does not exist! {}", e);
            exit(64);
        }
    };
    let content = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error getting file from path! {}", e);
            exit(64);
        }
    };
    run(&content);
}

fn run_prompt() -> io::Result<()> {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();

    loop {
        println!("=========================");
        println!("Welcome to the JLOX REPL");
        println!("=========================");
        print!("> ");
        io::stdout().flush()?;
        line.clear();
        let bytes_read = reader.read_line(&mut line)?;

        if bytes_read == 0 {
            break;
        }

        run(line.trim_end());
    }
    return Ok(());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 2 {
        println!("Usage: jlox [script]");
        exit(64);
    } else if args.len() == 2 {
        run_file(&args[1].to_string());
    } else {
        match run_prompt() {
            Ok(_) => {}
            Err(e) => {
                eprintln!("Something went wrong! {}", e);
                exit(64);
            }
        };
    }
}
