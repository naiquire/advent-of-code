use aoc_lib::input;

fn main() {
    let input = match input::download(2026, 1) {
        Ok(input) => println!("{}", input),
        Err(err) => eprintln!("Failed to download input: {}", err)
    };
}
