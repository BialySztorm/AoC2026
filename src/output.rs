use std::fs;
use std::path::PathBuf;

/// Records a solved answer for `day`/`part` in `outputs/dayXX_partN.txt`,
/// so you have a local log of what's already been submitted.
pub fn write_answer(day: u8, part: u8, answer: &str) {
    let path = output_path(day, part);
    fs::create_dir_all(path.parent().unwrap()).expect("failed to create outputs dir");
    fs::write(&path, answer).unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
}

fn output_path(day: u8, part: u8) -> PathBuf {
    PathBuf::from(format!("outputs/day{day:02}_part{part}.txt"))
}
