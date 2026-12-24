//! Project Euler Solutions Tests
//!
//! Test correct answers for implemented problems.

use project_euler::problems::{p001, p006, p007, p008, p009, p010, p011, p012, p013, p015, p016, p017, p018, p019, p020, p021, p022, p023, p024, p025, p026, p027, p031, p032, p033, p034, p035, p036, p037, p038, p039, p067};

#[test]
fn test_problem_001() {
    assert_eq!(p001::solve(), 233168);
}

#[test]
fn test_problem_001_example() {
    // Example from problem statement: below 10
    let result =
        p001::sum_multiples(3, 10) + p001::sum_multiples(5, 10) - p001::sum_multiples(15, 10);
    assert_eq!(result, 23);
}

#[test]
fn test_problem_006() {
    assert_eq!(p006::solve(), 25164150);
}

#[test]
fn test_problem_006_example() {
    // Example from problem statement: first 10 natural numbers
    assert_eq!(p006::sum_square_difference(10), 2640);
}

#[test]
fn test_problem_007() {
    assert_eq!(p007::solve(), 104743);
}

#[test]
fn test_problem_007_example() {
    // Example from problem statement: 6th prime is 13
    assert_eq!(p007::nth_prime(6), 13);
}

#[test]
fn test_problem_008() {
    assert_eq!(p008::solve(), 23514624000);
}

#[test]
fn test_problem_008_example() {
    // Example from problem statement: 4 adjacent digits = 9 × 9 × 8 × 9 = 5832
    // Testing with a simple string containing 9989 which has product 9 × 9 × 8 × 9 = 5832
    assert_eq!(p008::largest_product_in_series("9989", 4), 5832);
}

#[test]
fn test_problem_009() {
    assert_eq!(p009::solve(), 31875000);
}

#[test]
fn test_problem_009_example() {
    // Example from problem statement: 3 + 4 + 5 = 12
    let triplet = p009::find_pythagorean_triplet(12).unwrap();
    assert_eq!(triplet.a, 3);
    assert_eq!(triplet.b, 4);
    assert_eq!(triplet.c, 5);
    assert_eq!(triplet.product(), 60);
}

#[test]
fn test_problem_010() {
    assert_eq!(p010::solve(), 142913828922);
}

#[test]
fn test_problem_010_example() {
    // Example from problem statement: primes below 10 sum to 17
    assert_eq!(p010::sum_primes_below(10), 17);
}

#[test]
fn test_problem_011() {
    assert_eq!(p011::solve(), 70600674);
}

#[test]
fn test_problem_011_small_grid() {
    // Test with a small 4x4 grid
    let grid = vec![
        vec![1, 2, 3, 4],
        vec![5, 6, 7, 8],
        vec![9, 10, 11, 12],
        vec![13, 14, 15, 16],
    ];
    assert_eq!(p011::largest_product_in_grid(&grid), 43680);
}

#[test]
fn test_problem_012() {
    assert_eq!(p012::solve(), 76576500);
}

#[test]
fn test_problem_012_example() {
    // Example from problem statement: first triangle with > 5 divisors is 28
    assert_eq!(p012::first_triangle_with_divisors(5), 28);
}

#[test]
fn test_problem_013() {
    assert_eq!(p013::solve(), 5537376230);
}

#[test]
fn test_problem_013_string() {
    let result = p013::first_ten_digits_of_sum();
    assert_eq!(result, "5537376230");
    assert_eq!(result.len(), 10);
}

#[test]
fn test_problem_015() {
    assert_eq!(p015::solve(), 137846528820);
}

#[test]
fn test_problem_015_example() {
    // Example from problem statement: 6 routes through 2×2 grid
    assert_eq!(p015::lattice_paths(2), 6);
}

#[test]
fn test_problem_016() {
    assert_eq!(p016::solve(), 1366);
}

#[test]
fn test_problem_016_example() {
    // Example from problem statement: 2^15 = 32768, digit sum = 26
    assert_eq!(p016::power_digit_sum(2, 15), 26);
}

#[test]
fn test_problem_017() {
    assert_eq!(p017::solve(), 21124);
}

#[test]
fn test_problem_017_example() {
    // Example from problem statement: 1–5 = 3+3+5+4+4 = 19 letters
    assert_eq!(p017::total_letter_count(5), 19);
}

#[test]
fn test_problem_018() {
    assert_eq!(p018::solve(), 1074);
}

#[test]
fn test_problem_018_example() {
    // Example from problem statement: 4-row triangle, max path = 23
    let mut t = vec![vec![3], vec![7, 4], vec![2, 4, 6], vec![8, 5, 9, 3]];
    assert_eq!(p018::max_path_sum(&mut t), 23);
}

#[test]
fn test_problem_019() {
    assert_eq!(p019::solve(), 171);
}

#[test]
fn test_problem_019_example() {
    // 1900 was NOT a leap year (century, not ÷400)
    assert!(!p019::is_leap_year(1900));
    // 2000 WAS a leap year (÷400)
    assert!(p019::is_leap_year(2000));
}

#[test]
fn test_problem_020() {
    assert_eq!(p020::solve(), 648);
}

#[test]
fn test_problem_020_example() {
    // 10! = 3628800, digit sum = 27
    assert_eq!(p020::factorial_digit_sum(10), 27);
}

#[test]
fn test_problem_021() {
    assert_eq!(p021::solve(), 31626);
}

#[test]
fn test_problem_021_example() {
    // 220 and 284 are the only amicable pair below 300
    assert_eq!(p021::sum_amicable_below(300), 220 + 284);
}

#[test]
fn test_problem_022() {
    assert_eq!(p022::solve(), 871198282);
}

#[test]
fn test_problem_022_example() {
    // COLIN has alphabetical value 53 (C=3 + O=15 + L=12 + I=9 + N=14)
    assert_eq!(p022::alphabetical_value("COLIN"), 53);
}

#[test]
fn test_problem_023() {
    assert_eq!(p023::solve(), 4179871);
}

#[test]
fn test_problem_023_example() {
    // 12 is the smallest abundant number (1+2+3+4+6 = 16 > 12)
    let abundants = p023::abundant_numbers(13);
    assert_eq!(abundants, vec![12]);
}

#[test]
fn test_problem_024() {
    assert_eq!(p024::solve(), 2783915460);
}

#[test]
fn test_problem_024_example() {
    // Permutations of [0,1,2]: 012, 021, 102, 120, 201, 210
    // 3rd permutation is 102
    assert_eq!(p024::nth_permutation(3, 3), vec![1, 0, 2]);
}

#[test]
fn test_problem_025() {
    assert_eq!(p025::solve(), 4782);
}

#[test]
fn test_problem_025_example() {
    // From problem statement: F(12) = 144 is the first 3-digit Fibonacci number
    assert_eq!(p025::first_fib_with_digits(3), 12);
}

#[test]
fn test_problem_026() {
    assert_eq!(p026::solve(), 983);
}

#[test]
fn test_problem_026_example() {
    // 1/7 = 0.(142857) has the longest cycle for d < 10
    assert_eq!(p026::cycle_length(7), 6);
    assert_eq!(p026::longest_cycle_under(10), 7);
}

#[test]
fn test_problem_027() {
    assert_eq!(p027::solve(), -59231);
}

#[test]
fn test_problem_027_example() {
    // Euler's n² + n + 41 produces 40 consecutive primes
    assert_eq!(p027::consecutive_primes(1, 41), 40);
}

#[test]
fn test_problem_031() {
    assert_eq!(p031::solve(), 73682);
}

#[test]
fn test_problem_031_example() {
    // From problem statement: ways to make 5p with {1, 2, 5} = 4
    assert_eq!(p031::count_coin_combinations(5, &[1, 2, 5]), 4);
}

#[test]
fn test_problem_032() {
    assert_eq!(p032::solve(), 45228);
}

#[test]
fn test_problem_032_example() {
    // From problem statement: 39 × 186 = 7254 is pandigital 1–9
    assert!(project_euler::utils::digits::is_pandigital_1_9(&[39, 186, 7254]));
}

#[test]
fn test_problem_033() {
    assert_eq!(p033::solve(), 100);
}

#[test]
fn test_problem_033_example() {
    // From problem statement: exactly four non-trivial digit-cancelling fractions
    assert_eq!(
        p033::find_curious_fractions(),
        vec![(16, 64), (19, 95), (26, 65), (49, 98)]
    );
}

#[test]
fn test_problem_034() {
    assert_eq!(p034::solve(), 40730);
}

#[test]
fn test_problem_034_example() {
    // From problem statement: 145 = 1! + 4! + 5!
    assert_eq!(p034::digit_factorial_sum(145), 145);
}

#[test]
fn test_problem_035() {
    assert_eq!(p035::solve(), 55);
}

#[test]
fn test_problem_035_example() {
    // From problem statement: 13 circular primes below 100
    assert_eq!(p035::count_circular_primes_below(100), 13);
}

#[test]
fn test_problem_036() {
    assert_eq!(p036::solve(), 872187);
}

#[test]
fn test_problem_036_example() {
    // From problem statement: 585 = 1001001001 binary, palindromic in both bases
    assert!(p036::is_decimal_palindrome(585));
    assert!(p036::is_binary_palindrome(585));
}

#[test]
fn test_problem_037() {
    assert_eq!(p037::solve(), 748317);
}

#[test]
fn test_problem_037_example() {
    // From problem statement: 3797 is truncatable in both directions
    assert!(p037::is_left_truncatable(3797));
    assert!(p037::is_right_truncatable(3797));
}

#[test]
fn test_problem_038() {
    assert_eq!(p038::solve(), 932718654);
}

#[test]
fn test_problem_038_examples() {
    // From problem statement: 192 with (1,2,3) and 9 with (1,2,3,4,5)
    assert_eq!(p038::pandigital_multiple(192), Some(192384576));
    assert_eq!(p038::pandigital_multiple(9), Some(918273645));
}

#[test]
fn test_problem_039() {
    assert_eq!(p039::solve(), 840);
}

#[test]
fn test_problem_039_example() {
    // From problem statement: exactly three solutions for p = 120
    assert_eq!(p039::right_triangles(120).len(), 3);
}

#[test]
fn test_problem_067() {
    assert_eq!(p067::solve(), 7273);
}
