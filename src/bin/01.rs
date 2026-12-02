use advent_of_code_2015::shared::{PartSolution, Parts};

advent_of_code_2015::solution!(232_i32);

fn final_floor(instructions: &str) -> i32 {
    instructions
        .trim()
        .chars()
        .map(|instruction| match instruction {
            '(' => 1,
            ')' => -1,
            _ => panic!("Invalid instruction {}", instruction),
        })
        .sum()
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        final_floor(input).into()
    }

    fn part_2(&self, _input: &str) -> PartSolution {
        None.into()
    }
}

#[cfg(test)]
mod test {
    mod part_1 {
        use advent_of_code_2015::{test_example_part_1, test_part_1};

        #[test]
        fn outcome() {
            test_part_1!(232_i32);
        }

        #[test]
        fn example() {
            test_example_part_1!(-3_i32);
        }
    }

    mod part_2 {
        use advent_of_code_2015::shared::PartSolution;
        use advent_of_code_2015::{test_example_part_2, test_part_2};

        #[test]
        fn outcome() {
            test_part_2!(PartSolution::None);
        }

        #[test]
        fn example() {
            test_example_part_2!(PartSolution::None);
        }
    }
}
