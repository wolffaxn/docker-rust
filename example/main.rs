use std::io::{Error, ErrorKind};

fn echo(args: &[&str]) -> Result<(), Error> {
    if args.is_empty() {
        return Err(Error::new(ErrorKind::InvalidInput, "Too few arguments"));
    }
    println!("{}", args.join(" "));
    Ok(())
}

fn main() -> Result<(), Error> {
    let args = ["hello,", "world"];
    echo(&args)
}
