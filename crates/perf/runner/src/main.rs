use perf_runner::{Runner, compare::Comparison};
use std::{env, process};

fn main() {
    let mut args = env::args_os().skip(1).peekable();

    if args.next_if(|arg| arg == "--compare").is_none() {
        process::exit(Runner::new(args).run());
    }

    match Comparison::new(args) {
        Ok(comparison) => process::exit(comparison.run()),
        Err(error) => {
            eprintln!("Error: {error}");
            process::exit(2);
        }
    }
}
