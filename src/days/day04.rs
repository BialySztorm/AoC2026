
pub fn part1(input: &str) -> String {
    let codes: Vec<&str> = input.lines().map(|line| line.trim()).collect();
    let mut sum = 0;

    for code in codes {
        let chars: Vec<char> = code.chars().collect();
        let n = chars.len();

        for p in 1..=n {
            if period_works(&chars, p) {
                sum += p;
                // println!("{}", sum);
                break;
            }
        }
    }

    return sum.to_string();
}

fn period_works(chars: &Vec<char>, p: usize) -> bool {
    for i in 0..p {
        let mut color: char = '?';
        for c in chars.iter().skip(i).step_by(p) {
            if *c == '?' {
                continue;
            }
            if color != '?' && color != *c {
                return false;
            }
            color = *c;
        }
    }

    true
}

pub fn part2(input: &str) -> String {
    let chars: Vec<char> = input.lines().flat_map(|line| line.trim().chars()).collect();

    let n = chars.len();

    for p in 1..=n {
        if period_works(&chars, p) {
            // println!("{}", sum);
            return p.to_string();
        }
    }

    n.to_string()
}
