#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    // dbg!(input);
    let nums: Vec<usize> = input
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            other => {
                panic!("unexpected character: {other:?}")
            }
        })
        .collect();
    // dbg!(&nums);
    const DISTANCES: [[i32; 6]; 6] = [
        [6, 1, 2, 3, 4, 5], // state 0
        [5, 6, 1, 2, 3, 4], // state 1
        [4, 5, 6, 1, 2, 3], // state  2
        [3, 4, 5, 6, 1, 2], // state  3
        [2, 3, 4, 5, 6, 1], // state  4
        [1, 2, 3, 4, 5, 6], // state  5
    ];
    let mut sum = 0;
    let mut index = 0;
    for &next in &nums {
        sum += DISTANCES[index][next];
        index = next;
        // dbg!(&sum, next);
    }
    dbg!(sum);
    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
