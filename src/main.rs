mod day_01_secret_entrance;

fn main() {
    let input = include_str!("../inputs/01.txt");
    println!("{}", day_01_secret_entrance::part_1(input));
    println!("{}", day_01_secret_entrance::part_2(input));
}
