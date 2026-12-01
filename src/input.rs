use std::fs;
use std::path::PathBuf;

/// Reads the real puzzle input for `day` from `inputs/dayXX.txt`.
pub fn read_input(day: u8) -> String {
    read(input_path(day))
}

/// Reads the example input for `day` from `inputs/dayXX-example.txt`.
pub fn read_example(day: u8) -> String {
    read(example_path(day))
}

fn read(path: PathBuf) -> String {
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    content.trim_start_matches('\u{feff}').to_string()
}

fn input_path(day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/day{day:02}.txt"))
}

fn example_path(day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/day{day:02}-example.txt"))
}
