//! # Problem 37: Truncatable Primes
//!
//! The number 3797 is prime, and stays prime as digits are removed one at a
//! time from the left (3797, 797, 97, 7) or from the right (3797, 379, 37, 3).
//!
//! Find the sum of the only eleven primes that are both left- and
//! right-truncatable. (2, 3, 5, and 7 are not considered truncatable.)
//!
//! ## Approach
//!
//! Removing the last digit of a right-truncatable prime leaves a shorter
//! right-truncatable prime. So all of them can be grown from {2, 3, 5, 7} by
//! appending digits and keeping the primes: a breadth-first search, one level
//! per digit count. The left-truncatable ones are then filtered out of that set.
//!
//! Only 1, 3, 7, and 9 can be appended: an even last digit makes the number
//! divisible by 2, and a last digit of 5 makes it divisible by 5.
//!
//! When a level comes up empty, no longer number can qualify, so the search is
//! exhaustive. "Only eleven" is a result here, not an assumption.

use crate::utils::primes::is_prime;

/// Is `n` prime at every stage as digits are removed from the right?
///
/// Dropping the trailing digit is integer division: `3797 / 10 = 379`.
///
/// # Examples
/// ```
/// use project_euler::problems::p037::is_right_truncatable;
/// assert!(is_right_truncatable(3797)); // 3797, 379, 37, 3
/// assert!(!is_right_truncatable(97)); // 97 is prime, but 9 is not
/// ```
pub fn is_right_truncatable(n: u64) -> bool {
    std::iter::successors(Some(n), |&x| (x >= 10).then_some(x / 10)).all(is_prime)
}

/// Is `n` prime at every stage as digits are removed from the left?
///
/// Dropping leading digits is a remainder: `3797 % 1000 = 797`. We build the
/// suffixes shortest-first (7, 97, 797, 3797), so a bad last digit fails fast.
///
/// # Examples
/// ```
/// use project_euler::problems::p037::is_left_truncatable;
/// assert!(is_left_truncatable(3797)); // 3797, 797, 97, 7
/// assert!(!is_left_truncatable(31)); // 31 is prime, but 1 is not
/// ```
pub fn is_left_truncatable(n: u64) -> bool {
    std::iter::successors(Some(10u64), |&p| (p <= n).then(|| p * 10)).all(|p| is_prime(n % p))
}

/// Append each viable digit to every prime in `level`, keeping the primes.
///
/// # Examples
/// ```
/// use project_euler::problems::p037::grow;
/// assert_eq!(grow(&[3]), vec![31, 37]);
/// assert_eq!(grow(&[37]), vec![373, 379]);
/// ```
pub fn grow(level: &[u64]) -> Vec<u64> {
    level
        .iter()
        .flat_map(|&p| [1, 3, 7, 9].map(|d| p * 10 + d))
        .filter(|&n| is_prime(n))
        .collect()
}

/// All primes with two or more digits that are truncatable in both directions,
/// in ascending order.
pub fn truncatable_primes() -> Vec<u64> {
    let mut found = Vec::new();
    let mut level = grow(&[2, 3, 5, 7]); // single digits don't count
    while !level.is_empty() {
        found.extend(level.iter().copied().filter(|&n| is_left_truncatable(n)));
        level = grow(&level);
    }
    found
}

/// Solve Problem 37: sum of all two-way truncatable primes.
pub fn solve() -> u64 {
    truncatable_primes().iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Watch the tree grow and die out:
    /// `cargo test -p project_euler p037::tests::test_levels -- --nocapture`
    #[test]
    fn test_levels_die_out() {
        let mut level = vec![2, 3, 5, 7];
        let mut sizes = Vec::new();
        while !level.is_empty() {
            let both: Vec<_> = level.iter().filter(|&&n| is_left_truncatable(n)).collect();
            println!(
                "{} digits: {:>2} primes, both ways: {both:?}",
                sizes.len() + 1,
                level.len()
            );
            sizes.push(level.len());
            level = grow(&level);
        }
        assert_eq!(sizes, vec![4, 9, 14, 16, 15, 12, 8, 5]);
    }

    #[test]
    fn test_finds_the_eleven() {
        let found = truncatable_primes();
        assert_eq!(found.len(), 11);
        assert!(found.contains(&3797));
        assert!(found.iter().all(|&n| is_right_truncatable(n)));
    }

    /// Cross-check against the scan-and-stop approach.
    #[test]
    fn test_matches_brute_force_scan() {
        let scanned: Vec<u64> = (11..)
            .step_by(2)
            .filter(|&n| is_left_truncatable(n) && is_right_truncatable(n))
            .take(11)
            .collect();
        assert_eq!(truncatable_primes(), scanned);
    }

    #[test]
    fn test_problem_statement_example() {
        assert!(is_left_truncatable(3797));
        assert!(is_right_truncatable(3797));
    }

    #[test]
    fn test_one_direction_only() {
        // 97 -> 7 works from the left, but 97 -> 9 fails from the right
        assert!(is_left_truncatable(97));
        assert!(!is_right_truncatable(97));

        // 31 -> 3 works from the right, but 31 -> 1 fails from the left
        assert!(is_right_truncatable(31));
        assert!(!is_left_truncatable(31));
    }

    #[test]
    fn test_composite_is_never_truncatable() {
        // 27 = 3^3: suffix 7 and prefix 2 are prime, the number itself is not
        assert!(!is_left_truncatable(27));
        assert!(!is_right_truncatable(27));
    }
}
