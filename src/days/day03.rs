
pub fn part1(input: &str) -> String {
    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut counter = 0;

    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == '#' {
                for k in (i + 1)..map.len() {
                    for l in (j + 1)..map[0].len() {
                        if map[k][j] == '#' && map[k][l] == '#' && map[i][l] == '#' && k-i == l-j{
                            counter += 1;
                            // print!( "{}, {}, {}, {}, \n", i, j, k, l );
                        }
                    }
                }
            }
        }
    }

    return counter.to_string()
}

pub fn part2(input: &str) -> String {
    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let h = map.len() as i64;
    let w = map[0].len() as i64;

    let mut counter = 0;

    let is_tree = |x: i64, y: i64| -> bool {
        x >= 0 && x < h && y >= 0 && y < w && map[x as usize][y as usize] == '#'
    };

    for i in 0..map.len() {
        for j in 0..map[0].len() {
            if map[i][j] == '#' {
                for k in i..map.len() {
                    for l in (j + 1)..map[0].len() {
                        if map[k][l] == '#' {
                            let dx = k as i64 - i as i64;
                            let dy = l as i64 - j as i64;

                            let (x3, y3) = (k as i64 + dy, l as i64 - dx);
                            let (x4, y4) = (i as i64 + dy, j as i64 - dx);

                            if is_tree(x3, y3) && is_tree(x4, y4) {
                                counter += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    return counter.to_string()
}
