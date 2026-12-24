//! # Problem 39: Integer Right Triangles
//!
//! If p is the perimeter of a right triangle with whole-number sides {a, b, c},
//! there are exactly three solutions for p = 120:
//! {20, 48, 52}, {24, 45, 51}, {30, 40, 50}.
//!
//! For which value of p <= 1000 is the number of solutions maximised?
//!
//! ## Approach
//!
//! Two facts cut the search down:
//!
//! - **b follows from a.** Putting c = p - a - b into a^2 + b^2 = c^2 and
//!   solving for b gives b = p(p - 2a) / (2(p - a)). If that isn't a whole
//!   number, there is no triangle with that a.
//! - **p is always even.** Squaring keeps a number odd or even. If a and b are
//!   both even, or both odd, then c is even; if only one is odd, then c is odd.
//!   Either way a + b + c is even.
//!
//! So we count the triangles for each even p and keep the p with the most.

use super::p009::PythagoreanTriplet;

/// Every right triangle with whole-number sides and perimeter `p`.
///
/// Tries each shortest side a and works out b from it (see the module docs).
///
/// # Examples
/// ```
/// use project_euler::problems::p039::right_triangles;
/// assert_eq!(right_triangles(12).len(), 1); // 3, 4, 5
/// assert_eq!(right_triangles(120).len(), 3);
/// ```
pub fn right_triangles(p: u32) -> Vec<PythagoreanTriplet> {
    (1..p / 3)
        .filter_map(|a| {
            let top = p * (p - 2 * a);
            let bottom = 2 * (p - a);
            if !top.is_multiple_of(bottom) {
                return None;
            }
            let b = top / bottom;
            // `new` also rejects a > b, so each triangle is found only once
            PythagoreanTriplet::new(a, b, p - a - b)
        })
        .collect()
}

/// The perimeter up to `limit` with the most right triangles.
///
/// # Examples
/// ```
/// use project_euler::problems::p039::best_perimeter;
/// assert_eq!(best_perimeter(120), 120);
/// ```
pub fn best_perimeter(limit: u32) -> u32 {
    (2..=limit)
        .step_by(2)
        .max_by_key(|&p| right_triangles(p).len())
        .unwrap_or(0)
}

/// Solve Problem 39: the best perimeter up to 1000.
pub fn solve() -> u32 {
    best_perimeter(1000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problem_statement_example() {
        let sides: Vec<_> = right_triangles(120)
            .iter()
            .map(|t| (t.a, t.b, t.c))
            .collect();
        assert_eq!(sides, vec![(20, 48, 52), (24, 45, 51), (30, 40, 50)]);
    }

    #[test]
    fn test_agrees_with_problem_9() {
        // P9: exactly one triplet has perimeter 1000
        let found = right_triangles(1000);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].product(), 31_875_000);
    }

    /// Problem 9's search: try every a and b, with no algebra.
    fn right_triangles_two_loops(p: u32) -> Vec<PythagoreanTriplet> {
        (1..p / 3)
            .flat_map(|a| (a + 1..=(p - a) / 2).map(move |b| (a, b)))
            .filter_map(|(a, b)| PythagoreanTriplet::new(a, b, p - a - b))
            .collect()
    }

    #[test]
    fn test_formula_matches_two_loops() {
        for p in 0..=400 {
            assert_eq!(right_triangles(p), right_triangles_two_loops(p), "p = {p}");
        }
    }

    #[test]
    fn test_odd_perimeters_have_no_triangles() {
        assert!((1..=999).step_by(2).all(|p| right_triangles(p).is_empty()));
    }

    /// Show the leading perimeters:
    /// `cargo test -p project_euler p039::tests::test_winner -- --nocapture`
    #[test]
    fn test_winner_has_no_ties() {
        let mut counts: Vec<(usize, u32)> = (2..=1000)
            .step_by(2)
            .map(|p| (right_triangles(p).len(), p))
            .collect();
        counts.sort_unstable_by(|x, y| y.cmp(x));
        for (count, p) in counts.iter().take(8) {
            println!("p = {p:>4}: {count} triangles");
        }
        assert!(counts[0].0 > counts[1].0);
        assert_eq!(counts[0].1, solve());
    }

    #[test]
    fn test_no_triangles() {
        assert!(right_triangles(0).is_empty());
        assert!(right_triangles(11).is_empty());
    }
}
