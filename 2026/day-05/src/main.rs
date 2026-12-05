use aoc_lib::input;
use std::collections::HashMap;

fn main() {
    let _input: String = match input::download(2026, 4) {
        Ok(input) => input,
        Err(ex) => {
            eprintln!("Failed to download input: {}", ex);
            String::new()
        }
    };

    let part_one = solve_1();
    let part_two = solve_2();

    println!("{}", part_one);
    println!("{}", part_two);
}

fn solve_1() -> i32 {
    let mut targets_reached: HashMap<i32, i32> = HashMap::new();

    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|value| append(&value, 8)),
        Box::new(|value| append(&value, 9)),
        Box::new(|value| multiply(&value, 7)),
        Box::new(|value| multiply(&value, 8)),
        Box::new(|value| bksp(&value)),
        Box::new(|value| replace(&value, 0, 1)),
        Box::new(|value| replace(&value, 1, 9)),
        Box::new(|value| octal(&value)),
        Box::new(|value| divide(&value, 2)),
    ];

    press_button(0, 0, 3, &operations, &mut targets_reached);

    fn press_button(current_value: i32, mut presses: i32, max_presses: i32, operations: &[Box<dyn Fn(i32) -> i32>], targets_reached: &mut HashMap<i32, i32>) {
        presses += 1;
        if presses > max_presses {
            return;
        }

        let mut results: Vec<i32> = Vec::new();
        for operation in operations {
            let result: i32 = operation(current_value);
            if targets_reached.contains_key(&result) {
                if presses >= *targets_reached.get(&result).unwrap() {
                    continue;
                }
            }

            results.push(result);
            targets_reached.insert(result, presses);
        }

        for value in results {
            press_button(value, presses, max_presses, operations, targets_reached);
        }
    }

    return targets_reached.keys().into_iter().sum();
}

fn solve_2() -> i32 {
    let mut targets_reached: HashMap<i32, i32> = HashMap::new();

    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|value| append(&value, 8)),
        Box::new(|value| append(&value, 9)),
        Box::new(|value| multiply(&value, 7)),
        Box::new(|value| multiply(&value, 8)),
        Box::new(|value| bksp(&value)),
        Box::new(|value| replace(&value, 0, 1)),
        Box::new(|value| replace(&value, 1, 9)),
        Box::new(|value| octal(&value)),
        Box::new(|value| divide(&value, 2)),
    ];

    press_button(0, 0, &operations, &mut targets_reached);

    fn press_button(current_value: i32, mut presses: i32, operations: &[Box<dyn Fn(i32) -> i32>], targets_reached: &mut HashMap<i32, i32>) {
        presses += 1;

        let mut results: Vec<i32> = Vec::new();
        for operation in operations {
            let result: i32 = operation(current_value);
            if result.to_string().len() > 4 {
                continue;
            }

            if targets_reached.contains_key(&result) {
                if presses >= targets_reached[&result] {
                    continue;
                }
            }

            results.push(result);
            targets_reached.insert(result, presses);
        }

        for value in results {
            press_button(value, presses, operations, targets_reached);
        }
    }

    return targets_reached.keys().into_iter().sum();
}


fn append(value: &i32, button: i32) -> i32 {
    return *value * 10 + button;
}

fn multiply(value: &i32, button: i32) -> i32 {
    return *value * button;
}

fn divide(value: &i32, button: i32) -> i32 {
    return *value / button;
}

fn replace(value: &i32, a: i32, b: i32) -> i32 {
    value.to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .unwrap()
}

fn octal(value: &i32) -> i32 {
    return format!("{value:o}").parse().unwrap();
}

fn bksp(value: &i32) -> i32 {
    return *value / 10;
}
