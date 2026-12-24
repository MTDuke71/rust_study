//! Decimal digit utilities

/// Check whether the concatenation of the digits of `nums` is exactly the
/// 1-through-9 pandigital — uses each digit 1..=9 once, no zeros, no duplicates.
///
/// Uses a 16-bit mask where bit `d` (1..=9) is set when digit `d` is seen.
/// Detects duplicates by checking the bit before setting it. The combined
/// loop short-circuits on the very first invalid digit, which is faster
/// than computing per-number masks separately.
///
/// # Examples
/// ```
/// use project_euler::utils::digits::is_pandigital_1_9;
/// assert!(is_pandigital_1_9(&[39, 186, 7254]));
/// assert!(!is_pandigital_1_9(&[39, 186, 7000])); // contains 0
/// assert!(!is_pandigital_1_9(&[12, 34, 5678]));  // missing digit 9
/// ```
pub fn is_pandigital_1_9(nums: &[u64]) -> bool {
    const TARGET: u16 = 0b11_1111_1110; // bits 1..=9
    let mut bits: u16 = 0;
    for &n in nums {
        let mut x = n;
        while x > 0 {
            let d = (x % 10) as u16;
            if d == 0 {
                return false;
            }
            let bit = 1u16 << d;
            if bits & bit != 0 {
                return false; // duplicate digit (within or across numbers)
            }
            bits |= bit;
            x /= 10;
        }
    }
    bits == TARGET
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_pandigital_problem_example() {
        // 39 × 186 = 7254 is the canonical example
        assert!(is_pandigital_1_9(&[39, 186, 7254]));
    }

    #[test]
    fn test_is_pandigital_rejects_zero() {
        assert!(!is_pandigital_1_9(&[10, 234, 5678]));
    }

    #[test]
    fn test_is_pandigital_rejects_duplicates() {
        // Duplicate 1: 11 × 234 = 2574, but 11 has duplicate 1
        assert!(!is_pandigital_1_9(&[11, 234, 5678]));
    }

    #[test]
    fn test_is_pandigital_rejects_wrong_digit_count() {
        // Total digits = 8, missing one
        assert!(!is_pandigital_1_9(&[1, 234, 5678]));
    }
}
