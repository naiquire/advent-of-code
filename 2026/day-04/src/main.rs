use aoc_lib::input;

fn main() {
    let input: String = match input::download(2026, 4) {
        Ok(input) => input,
        Err(ex) => {
            eprintln!("Failed to download input: {}", ex);
            String::new()
        }
    };

    let barcodes: Vec<Vec<char>> = parse_input(&input);
    let part_one = solve_1(&barcodes);
    let part_two = solve_2(&barcodes);

    println!("{}", part_one);
    println!("{}", part_two);
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    return input.lines().map(|x| x.chars().collect()).collect();
}

fn solve_1(barcodes: &Vec<Vec<char>>) -> i32 {
    let mut min_instructions: i32 = 0;
    for barcode in barcodes {
        min_instructions += check_barcode(barcode);
    }

    return min_instructions;
}

fn solve_2(barcodes: &Vec<Vec<char>>) -> i32 {
    let mut barcode: Vec<char> = Vec::new();
    for ele in barcodes {
        for ele in ele {
            barcode.push(*ele);
        }
    }

    return check_barcode(&barcode);
}

fn check_barcode(barcode: &Vec<char>) -> i32 {
    let mut chunk_size: usize = 1;
    'next_size: loop {
        for i in 0..chunk_size {
            let mut current: char = '#';               
            for chunk in barcode.chunks(chunk_size) {
                if i >= chunk.len() || chunk[i] == '?' {
                    continue;
                }

                if current != '#' && (chunk[i] != '?' && chunk[i] != current) {
                    chunk_size += 1;
                    continue 'next_size;
                }

                current = chunk[i];
            }
        }

        return chunk_size as i32;
    }
}
