mod days;
use days::*;
use std::env;
fn main() {
    for arg in env::args() {
        let num_day = arg.parse::<u32>();
        if let Ok(num) = num_day {
            match num {
                1 => day1::day1(num),
                2 => day2::day2(num),
                3 => day3::day3(num),
                4 => day4::day4(num),
                5 => day5::day5(num),
                6 => day6::day6(num),
                7 => day7::day7(num),
                //8 => day8::day8(num),
                _ => println!("invalid arg!!!!!!!!"),
            }
        }
    }
}
