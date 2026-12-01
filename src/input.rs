use std::fs;
use std::path::PathBuf;

/// Reads the puzzle input for `day` from `inputs/dayXX.txt`.
pub fn read_input(day: u8) -> String {
    let path = input_path(day);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

fn input_path(day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/day{day:02}.txt"))
}
