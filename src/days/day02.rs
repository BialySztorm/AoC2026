use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let program: Vec<char> = input.lines().next().unwrap().chars().collect();

    let waypoints: Vec<char> = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv".chars().collect();

    let mut current = 0;
    let mut position = 0;

    let mut it = waypoints.iter().cycle();

    loop{
        let c = it.next().unwrap();
        if c == &program[current]{
            current += 1;
        }
        if current >= program.len() {
            break;
        }
        position += 1;
    }

    return position.to_string();

}

pub fn part2(input: &str) -> String {
    let program: Vec<char> = input.lines().next().unwrap().chars().collect();

    let waypoints: Vec<char> = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv".chars().collect();

    let mut counts: HashMap<char, i64> = HashMap::new();
    for ch in &program {
        *counts.entry(*ch).or_insert(0) += 1;
    }

    let mut position = 0;
    let mut distance = 6;

    loop{
        let current = waypoints[(position+distance)%waypoints.len()];

        if counts.get(&current).copied().unwrap_or(0) >= 1 {
            position += distance;
            distance = 6;
            *counts.entry(current).or_insert(0) -= 1;
            if counts.get(&current).unwrap() <= &0 {
                counts.remove(&current);
            }
        }
        else {
            distance -= 1;
        }

        if distance == 0 || counts.is_empty() {
            break;
        }
    }

    return position.to_string();
}
