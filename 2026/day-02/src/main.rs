use aoc_lib::input;
use std::collections::HashMap;

fn main() {
    let input: String = match input::download(2026, 2) {
        Ok(input) => input,
        Err(ex) => {
            eprintln!("Failed to download input: {}", ex);
            String::new()
        }
    };

    let program = parse_input(&input);
    let part_one: i32 = solve_1(&program);
    let part_two: i32 = solve_2(&program);

    println!("{}", part_one);
    println!("{}", part_two);
}

fn parse_input(input: &str) -> Vec<char> {
    return input.trim().chars().collect();
}

fn solve_1(program: &Vec<char>) -> i32 {
    let map: HashMap<char, i32> = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let length: i32 = map.len() as i32;
    let mut distance: i32 = 0;
    let mut current: char = 'r';
    
    for c in program {
        let mut jump: i32 = ((map[&c] - map[&current]) + length) % length;
        if jump == 0 {
            jump = length;
        }

        distance += jump;
        current = *c;
    }

    return distance;
}

fn solve_2(program: &Vec<char>) -> i32 {
    let mut list: Vec<char> = Vec::new();
    let ordered_chars: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    for c in ordered_chars {
        list.extend(program.iter().filter(|x: &&char| **x == c));
    }
    
    return solve_1(&list);
}