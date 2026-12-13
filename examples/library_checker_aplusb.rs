use std::io;

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut values = input.split_whitespace();
    let a: u64 = values.next().unwrap().parse().unwrap();
    let b: u64 = values.next().unwrap().parse().unwrap();
    println!("{}", a + b);
    Ok(())
}
