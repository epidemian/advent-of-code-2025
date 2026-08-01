pub fn part_1(input: &str) -> i32 {
    let mut pos = 50;
    let mut zeros = 0;
    for line in input.lines() {
        let d: i32 = match line.chars().next() {
            Some('R') => line[1..].parse().unwrap(),
            Some('L') => -line[1..].parse::<i32>().unwrap(),
            _ => continue,
        };
        pos = (pos + d).rem_euclid(100);
        if pos == 0 {
            zeros += 1;
        }
    }
    zeros
}

pub fn part_2(input: &str) -> i32 {
    let mut pos = 50;
    let mut zeros = 0;
    for line in input.lines() {
        let d: i32 = match line.chars().next() {
            Some('R') => line[1..].parse().unwrap(),
            Some('L') => -line[1..].parse::<i32>().unwrap(),
            _ => continue,
        };
        for _ in 0..d.abs() {
            pos = (pos + d.signum()).rem_euclid(100);
            if pos == 0 {
                zeros += 1;
            }
        }
    }
    zeros
}

#[test]
fn test_sample() {
    let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";
    assert_eq!(part_1(input), 3);
    assert_eq!(part_2(input), 6);
}
