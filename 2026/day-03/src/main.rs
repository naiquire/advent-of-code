use aoc_lib::input;
use std::collections::HashSet;

fn main() {
    let input: String = match input::download(2026, 3) {
        Ok(input) => input,
        Err(ex) => {
            eprintln!("Failed to download input: {}", ex);
            String::new()
        }
    };

    let grid = parse_input(&input);
    let part_one: i32 = solve_1(&grid);
    let part_two: i32 = solve_2(&grid);

    println!("{}", part_one);
    println!("{}", part_two);
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    return input.lines().map(|x| x.chars().collect()).collect();
}

fn solve_1(grid: &Vec<Vec<char>>) -> i32 {
    let mut count: i32 = 0;

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != '#' {
                continue;
            }

            for k in (j+1)..grid[i].len() {
                if grid[i][k] != '#' {
                    continue;
                }

                let offset_i = i + k - j;
                if offset_i >= grid.len() {
                    continue;
                }

                if grid[offset_i][j] == '#' && grid[offset_i][k] == '#' {
                    count += 1;
                }
            }
        }
    }

    return count;
}

fn solve_2(grid: &Vec<Vec<char>>) -> i32 {
    let mut set: HashSet<Vec<(i32, i32)>> = HashSet::new();

    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] != '#' {
                continue;
            }

            for k in i..grid.len() {
                for l in j..grid[k].len() {
                    if grid[k][l] != '#' || (i, j) >= (k, l) {
                        continue;
                    }

                    let coord_1: (i32, i32) = (i as i32, j as i32);
                    let coord_2: (i32, i32) = (k as i32, l as i32);

                    let dx: i32 = coord_2.0 - coord_1.0;
                    let dy: i32 = coord_2.1 - coord_1.1;

                    let offsets: [(i32, i32); 2] = [ (dy, -dx), (-dy, dx) ];

                    // for each possible arrangement
                    for (dr, dc) in offsets {
                        let coord_3 = (coord_1.0 + dr, coord_1.1 + dc);
                        let coord_4 = (coord_2.0 + dr, coord_2.1 + dc);

                        // get chars at the other two corners
                        let char_at_3 = grid.get(coord_3.0 as usize).and_then(|row: &Vec<char>| row.get(coord_3.1 as usize));
                        let char_at_4 = grid.get(coord_4.0 as usize).and_then(|row: &Vec<char>| row.get(coord_4.1 as usize));

                        // add square to hashset
                        if char_at_3 == Some(&'#') && char_at_4 == Some(&'#') {
                            let mut corners: Vec<(i32, i32)> = vec![coord_1, coord_2, coord_3, coord_4];
                            corners.sort();
                            set.insert(corners);
                        }
                    }
                }
            }
        }
    }

    return set.len() as i32;
}
