
pub fn solve_day2_1(input: &str) -> usize {
    const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut distance = 0;
    let mut current = 'r';
    for next in input.chars() {
        let index_of_current = COLORS.iter().position(|c| *c == current).unwrap();
        let index_of_next =  COLORS.iter().position(|c| *c == next).unwrap();

        if index_of_current == index_of_next {
            distance += 6;
        } else if index_of_current < index_of_next {
            distance += index_of_next - index_of_current;
        } else {
            distance += 6 + index_of_next - index_of_current;
        }

        current = next;
    }
    distance
}

#[cfg(test)]
mod tests {
    use crate::day2;

    #[test]
    fn test_solve_day2_1_1() {
        let input = "obbvb";
        assert_eq!(day2::solve_day2_1(input), 16);
    }

    #[test]
    fn test_solve_day2_1_2() {
        let input = "roygbv";
        assert_eq!(day2::solve_day2_1(input), 11);
    }

    #[test]
    fn test_solve_day2_1_3() {
        let input = "vbgyor";
        assert_eq!(day2::solve_day2_1(input), 30);
    }

    #[test]
    fn test_solve_day2_1_4() {
        let input = "vvvvvv";
        assert_eq!(day2::solve_day2_1(input), 35);
    }
}
