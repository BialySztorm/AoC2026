mod days;
mod input;
mod output;
mod utils;

use days::*;

#[derive(Clone, Copy)]
enum Dataset {
    Real,
    Example,
}

impl Dataset {
    fn label(self) -> &'static str {
        match self {
            Dataset::Real => "real",
            Dataset::Example => "example",
        }
    }

    fn load(self, day: u8) -> String {
        match self {
            Dataset::Real => input::read_input(day),
            Dataset::Example => input::read_example(day),
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    let dataset = if let Some(pos) = args.iter().position(|a| a == "--example" || a == "-e") {
        args.remove(pos);
        Some(Dataset::Example)
    } else if let Some(pos) = args.iter().position(|a| a == "--real" || a == "-r") {
        args.remove(pos);
        Some(Dataset::Real)
    } else {
        None
    };

    let mut args = args.into_iter();

    let day: u8 = args
        .next()
        .expect("usage: cargo run -- <day> [part] [--example|--real]")
        .parse()
        .expect("day must be a number between 1 and 25");

    let part: Option<u8> = args.next().map(|s| s.parse().expect("part must be 1 or 2"));

    let parts: &[u8] = match part {
        Some(p) => &[p],
        None => &[1, 2],
    };

    let datasets: &[Dataset] = match dataset {
        Some(d) => &[d],
        None => &[Dataset::Example, Dataset::Real],
    };

    for &dataset in datasets {
        let data = dataset.load(day);
        for &part in parts {
            let answer = solve(day, part, &data);
            println!("Day {day} part {part} ({}): {answer}", dataset.label());
            if matches!(dataset, Dataset::Real) {
                output::write_answer(day, part, &answer);
            }
        }
    }
}

fn solve(day: u8, part: u8, data: &str) -> String {
    match (day, part) {
        (1, 1) => day01::part1(data),
        (1, 2) => day01::part2(data),
        (2, 1) => day02::part1(data),
        (2, 2) => day02::part2(data),
        (3, 1) => day03::part1(data),
        (3, 2) => day03::part2(data),
        (4, 1) => day04::part1(data),
        (4, 2) => day04::part2(data),
        (5, 1) => day05::part1(data),
        (5, 2) => day05::part2(data),
        (6, 1) => day06::part1(data),
        (6, 2) => day06::part2(data),
        (7, 1) => day07::part1(data),
        (7, 2) => day07::part2(data),
        (8, 1) => day08::part1(data),
        (8, 2) => day08::part2(data),
        (9, 1) => day09::part1(data),
        (9, 2) => day09::part2(data),
        (10, 1) => day10::part1(data),
        (10, 2) => day10::part2(data),
        (11, 1) => day11::part1(data),
        (11, 2) => day11::part2(data),
        (12, 1) => day12::part1(data),
        (12, 2) => day12::part2(data),
        (13, 1) => day13::part1(data),
        (13, 2) => day13::part2(data),
        (14, 1) => day14::part1(data),
        (14, 2) => day14::part2(data),
        (15, 1) => day15::part1(data),
        (15, 2) => day15::part2(data),
        (16, 1) => day16::part1(data),
        (16, 2) => day16::part2(data),
        (17, 1) => day17::part1(data),
        (17, 2) => day17::part2(data),
        (18, 1) => day18::part1(data),
        (18, 2) => day18::part2(data),
        (19, 1) => day19::part1(data),
        (19, 2) => day19::part2(data),
        (20, 1) => day20::part1(data),
        (20, 2) => day20::part2(data),
        (21, 1) => day21::part1(data),
        (21, 2) => day21::part2(data),
        (22, 1) => day22::part1(data),
        (22, 2) => day22::part2(data),
        (23, 1) => day23::part1(data),
        (23, 2) => day23::part2(data),
        (24, 1) => day24::part1(data),
        (24, 2) => day24::part2(data),
        (25, 1) => day25::part1(data),
        (25, 2) => day25::part2(data),
        _ => panic!("unknown day/part: {day}/{part}"),
    }
}
