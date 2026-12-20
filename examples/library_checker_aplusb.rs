use competition::Scanner;
use std::io;

fn main() -> io::Result<()> {
    let mut sc = Scanner::new(io::read_to_string(io::stdin())?);
    println!("{}", sc.u64() + sc.u64());
    Ok(())
}
