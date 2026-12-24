//! # Problem 38: Pandigital Multiples
//!
//! Joining 192 x 1, 192 x 2, and 192 x 3 gives 192384576, which uses each digit
//! 1 to 9 exactly once. It is the concatenated product of 192 and (1, 2, 3).
//!
//! What is the largest 1 to 9 pandigital 9-digit number that can be formed as
//! the concatenated product of an integer with (1, 2, ..., n) where n > 1?
//!
//! ## Approach
//!
//! The problem gives one answer to beat: 918273645, made from 9. The joined
//! number starts with x itself, so a better x must also start with 9. Counting
//! digits then leaves only one length:
//!
//! - 9_ joins to 2, 5, 8, 11 digits, and 9__ to 3, 7, 11. Neither hits 9.
//! - 9___ joins to 4 + 5 = 9 digits, with n = 2.
//!
//! So x has four different nonzero digits starting with 9: 9123 to 9876. A
//! larger x gives a larger result, so we count down and stop at the first hit.

use crate::utils::digits::is_pandigital_1_9;

/// Join x * 1, x * 2, ... until there are at least 9 digits, and return the
/// result if it is 1 to 9 pandigital.
///
/// # Examples
/// ```
/// use project_euler::problems::p038::pandigital_multiple;
/// assert_eq!(pandigital_multiple(192), Some(192384576)); // n = 3
/// assert_eq!(pandigital_multiple(9), Some(918273645)); // n = 5
/// assert_eq!(pandigital_multiple(10), None);
/// ```
pub fn pandigital_multiple(x: u64) -> Option<u64> {
    // n > 1 means at least two products, and five digits or more would then
    // give at least ten digits.
    if !(1..=9999).contains(&x) {
        return None;
    }
    let mut joined = x;
    let mut n = 2;
    while joined < 100_000_000 {
        let product = x * n;
        joined = joined * 10u64.pow(product.ilog10() + 1) + product;
        n += 1;
    }
    is_pandigital_1_9(&[joined]).then_some(joined)
}

/// Solve Problem 38: largest pandigital concatenated product.
pub fn solve() -> u64 {
    (9123..=9876)
        .rev()
        .find_map(pandigital_multiple)
        .unwrap_or(918_273_645) // the problem's own example, if nothing beats it
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problem_statement_examples() {
        assert_eq!(pandigital_multiple(192), Some(192_384_576));
        assert_eq!(pandigital_multiple(9), Some(918_273_645));
    }

    #[test]
    fn test_out_of_range() {
        assert_eq!(pandigital_multiple(0), None);
        // 123456789 is pandigital, but only with n = 1
        assert_eq!(pandigital_multiple(123_456_789), None);
    }

    /// Check the narrowed search against every possible x. To see them all:
    /// `cargo test -p project_euler p038::tests::test_matches -- --nocapture`
    #[test]
    fn test_matches_full_search() {
        let all: Vec<(u64, u64)> = (1..=9999)
            .filter_map(|x| pandigital_multiple(x).map(|joined| (x, joined)))
            .collect();
        for (x, joined) in &all {
            println!("{x:>4} -> {joined}");
        }
        assert_eq!(all.iter().map(|&(_, joined)| joined).max(), Some(solve()));
    }
}
