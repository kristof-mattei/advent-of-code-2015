use advent_of_code_2015::shared::{PartSolution, Parts};

advent_of_code_2015::solution!(1_606_483_u32);

fn wrapping_paper(present: &str) -> u32 {
    let mut dimensions = present
        .split('x')
        .map(|dimension| dimension.parse::<u32>().unwrap());

    let (Some(length), Some(width), Some(height), None) = (
        dimensions.next(),
        dimensions.next(),
        dimensions.next(),
        dimensions.next(),
    ) else {
        panic!("Expected `LxWxH`, got {}", present);
    };

    let sides = [length * width, width * height, height * length];

    let slack = sides.iter().min().unwrap();

    2 * sides.iter().sum::<u32>() + slack
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        input.lines().map(wrapping_paper).sum::<u32>().into()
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
            test_part_1!(1_606_483_u32);
        }

        #[test]
        fn example() {
            test_example_part_1!(101_u32);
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
