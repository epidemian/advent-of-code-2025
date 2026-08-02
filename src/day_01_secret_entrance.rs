use std::iter::repeat_n;

pub fn part_1(input: &str) -> u32 {
    let moves = parse_moves(input);
    count_zeros(moves)
}

pub fn part_2(input: &str) -> u32 {
    // Same as part 1, but moving one by one.
    let moves = parse_moves(input).flat_map(|m| repeat_n(m.signum(), m.unsigned_abs() as usize));
    count_zeros(moves)
}

fn parse_moves(input: &str) -> impl Iterator<Item = i32> {
    input
        .lines()
        .filter_map(|line| match line.split_at_checked(1)? {
            ("R", rest) => rest.parse().ok(),
            ("L", rest) => rest.parse().ok().map(|d: i32| -d),
            _ => None,
        })
}

fn count_zeros(moves: impl Iterator<Item = i32>) -> u32 {
    let mut pos = 50;
    let mut zeros = 0;
    for m in moves {
        pos = (pos + m).rem_euclid(100);
        zeros += (pos == 0) as u32;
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

#[test]
fn test_bad_inputs() {
    assert_eq!(part_1(""), 0);
    assert_eq!(part_1("foobar"), 0);
    assert_eq!(part_1("Rxx"), 0);
    assert_eq!(part_1("💩"), 0);
}
