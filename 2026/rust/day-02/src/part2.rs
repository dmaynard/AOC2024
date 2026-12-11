#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    // Count each color in greedy order starting from red:
    // r -> v -> b -> g -> y -> o
    let mut red = 0usize;
    let mut violet = 0usize;
    let mut blue = 0usize;
    let mut green = 0usize;
    let mut yellow = 0usize;
    let mut orange = 0usize;

    for c in input.trim().chars() {
        match c {
            'r' => red += 1,
            'v' => violet += 1,
            'b' => blue += 1,
            'g' => green += 1,
            'y' => yellow += 1,
            'o' => orange += 1,
            other => panic!("unexpected character: {other:?}"),
        }
    }

    // Repeating the current color travels 6.
    // Stepping back to the next color in reverse ring order loses 1 per step
    // (plus 1 extra for each skipped color with count 0).
    let counts_in_order = [red, violet, blue, green, yellow, orange];
    let mut total_distance = 0usize;
    let mut step_penalty = 0usize;

    for count in counts_in_order {
        if count > 0 {
            total_distance += count * 6 - step_penalty;
            step_penalty = 1;
        } else {
            step_penalty += 1;
        }
    }

    Ok(total_distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
