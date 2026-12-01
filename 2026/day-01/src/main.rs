use aoc_lib::input;
use std::collections::HashMap;

fn main() {
    let input: String = match input::download(2026, 1) {
        Ok(input) => input,
        Err(ex) => {
            eprintln!("Failed to download input: {}", ex);
            String::new()
        }
    };

    let ids: Vec<i32> = parse_input(input);

    let part_one: i32 = solve_1(&ids);
    let part_two: i32 = solve_2(&ids);

    println!("{}", part_one);
    println!("{}", part_two);
}

fn parse_input(input: String) -> Vec<i32> {
    let mut vals: Vec<i32> = Vec::<i32>::new();
    for line in input.lines() {
        vals.push(line.parse::<i32>().unwrap());
    }

    vals
}

fn solve_1(ids: &Vec<i32>) -> i32 {
    let mut frequency: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        if frequency.contains_key(&id) {
            *frequency.get_mut(&id).unwrap() += 1;
        } else {
            frequency.insert(*id, 1);
        }
    }

    while frequency.len() > 3 {
        let mut min: (i32, i32) = (0, i32::MAX);
        for ele in frequency.keys() {
            if frequency[&ele] < min.1 {
                min = (*ele, frequency[&ele]);
            }
        }

        frequency.remove(&min.0);
    }

    let mut product = 1;
    for key in frequency.keys() {
        product *= key
    }

    product
}

fn solve_2(ids: &Vec<i32>) -> i32 {
    let mut frequency: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        if frequency.contains_key(&id) {
            *frequency.get_mut(&id).unwrap() += 1;
        } else {
            frequency.insert(*id, 1);
        }
    }

    while frequency.len() > 3 {
        let mut max: (i32, i32) = (0, -1);
        for ele in frequency.keys() {
            if frequency[&ele] > max.1 {
                max = (*ele, frequency[&ele]);
            }
        }

        frequency.remove(&max.0);
    }

    let mut product = 1;
    for key in frequency.keys() {
        product *= key
    }

    product
}
