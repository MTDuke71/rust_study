# Project Euler Problem 37: Truncatable Primes

**Solved**: 2026-12-23
**Difficulty**: Level 0 (2%)
**Category**: Number Theory / Primes / Tree Search

## Problem Summary

3797 stays prime as digits are removed from the left (3797, 797, 97, 7) and
from the right (3797, 379, 37, 3). Find the sum of the only eleven primes with
two or more digits that work in both directions.

## Key Idea: Grow the Candidates

If 3797 is right-truncatable, then so is 379, because its truncations are just
the rest of the same list. So every right-truncatable prime is a shorter one
with a digit appended, and they form a tree rooted at 2, 3, 5, and 7:

```text
3 ─┬─ 31 ─┬─ 311 ── 3119 ── 31193
   │      ├─ 313 ─┬─ 3137 ── 31379
   │      │       └─ ...
   │      └─ ...
   └─ 37 ─┬─ 373 ─┬─ 3733 ...
          │       └─ 3739 ...
          └─ 379 ─┬─ 3793 ...
                  └─ 3797
```

A composite number is a dead end: nothing below it can be right-truncatable, so
the whole branch is skipped.

## Which Digits Can Appear

**Appended digits must be 1, 3, 7, or 9.** For a number with two or more
digits, an even last digit makes it divisible by 2, and a last digit of 0 or 5
makes it divisible by 5.

This is the P35 digit rule with one difference. In [[project-euler-p035]] every
digit rotates into last place, so 2 and 5 are banned everywhere. Here the first
digit never becomes the last digit of a longer number, so 2 and 5 are allowed
in front. That is how 23 and 53 qualify.

**For two-way truncatable primes:**

| Position | Allowed digits | Reason |
|---|---|---|
| First | 2, 3, 5, 7 | It is the final number left when truncating from the right |
| Middle | 1, 3, 7, 9 | It is the last digit of some prefix |
| Last | 3, 7 | It must be prime alone, and 2 or 5 would divide the number |

## Why the Search Ends

An empty level has no children, so every later level is empty too. The search
therefore finds every right-truncatable prime, and filtering that set finds
every two-way one. "Only eleven" is a result, not an assumption.

| Digits | Right-truncatable | Children per prime | Predicted, 10 / ln n | Also left-truncatable |
|---|---|---|---|---|
| 1 | 4 | 2.25 | 2.80 | (excluded) |
| 2 | 9 | 1.56 | 1.64 | 23, 37, 53, 73 |
| 3 | 14 | 1.14 | 1.20 | 313, 317, 373, 797 |
| 4 | 16 | 0.94 | 0.95 | 3137, 3797 |
| 5 | 15 | 0.80 | 0.78 | none |
| 6 | 12 | 0.67 | 0.65 | 739397 |
| 7 | 8 | 0.62 | 0.57 | none |
| 8 | 5 | 0 | 0.50 | none |
| 9 | 0 | | | search over |

That is 83 right-truncatable primes in total. The largest is 73939133.

**Why the tree thins out (a heuristic, not a proof).** Near n, about 1 in ln n
numbers is prime ([[prime-number-theory]]). Primes above 5 only end in 1, 3, 7,
or 9, so numbers with those endings are prime 2.5 times as often: about
2.5 / ln n. With four candidates, each prime should have about 10 / ln n
children. That falls below 1 once n passes e¹⁰ ≈ 22,000, which is where the
levels start to shrink. The proof is still the empty ninth level.

## Rust Implementation

One level of growth ([p037.rs](../../project_euler/src/problems/p037.rs)):

```rust
pub fn grow(level: &[u64]) -> Vec<u64> {
    level
        .iter()
        .flat_map(|&p| [1, 3, 7, 9].map(|d| p * 10 + d))
        .filter(|&n| is_prime(n))
        .collect()
}
```

The search is a breadth-first search, one level per digit count. A tree never
reaches the same number twice, so it needs no visited set:

```rust
let mut level = grow(&[2, 3, 5, 7]);
while !level.is_empty() {
    found.extend(level.iter().copied().filter(|&n| is_left_truncatable(n)));
    level = grow(&level);
}
```

- **Truncation is integer arithmetic:** `n / 10` drops the last digit and
  `n % 10^k` keeps the last k digits, so no strings are needed.
- **`is_prime` instead of a sieve:** growing tests only 332 numbers (4 for each
  of the 83 primes), but they reach 9 digits. A sieve that large would cost far
  more than the few tests it replaced.

## Growing vs Scanning

The alternative is to test 11, 13, 15, ... and stop at the eleventh hit.

| | Grow | Scan and stop |
|---|---|---|
| Candidates generated | 332 | 369,694 |
| Time (release) | ~44 µs | ~3.8 ms |
| Needs to be told "eleven" | No | Yes |

Growing is about 87× faster. The test `test_matches_brute_force_scan` checks
that both find the same primes.

## Answer

23 + 37 + 53 + 73 + 313 + 317 + 373 + 797 + 3137 + 3797 + 739397 = **748317**

## The Pattern to Reuse

When every valid answer contains a smaller valid answer, build answers up from
the small ones instead of testing every number. Each failure then rules out a
whole branch.

## Links

- [[project-euler-p035]]: circular primes, the stricter version of the digit rule
- [[project-euler-p036]]: previous problem
- [[primality-fundamentals]]: the 6k ± 1 trial division behind `is_prime`
- [[prime-number-theory]]: prime density, used in the heuristic above
- [[BFS Algorithms]]: level-by-level search
- [Truncatable Prime (Wolfram MathWorld)](https://mathworld.wolfram.com/TruncatablePrime.html)
