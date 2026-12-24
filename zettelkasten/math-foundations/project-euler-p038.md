# Project Euler Problem 38: Pandigital Multiples

**Solved**: 2026-12-23
**Difficulty**: Level 1 (5%)
**Category**: Combinatorics / Digit Manipulation

## Problem Summary

Multiply x by 1, 2, ..., n (with n > 1) and join the products. Find the largest
result that uses each digit 1 to 9 exactly once.

Example: 192 gives 192, 384, 576, which joins to 192384576.

## Narrowing the Search

**The first digit is 9.** The problem supplies an answer to beat: 918273645,
made from x = 9. The joined number starts with x itself, so any x that beats it
must also start with 9.

**x has four digits.** The joined result must have exactly 9 digits:

| x              | ×1 | ×1, ×2       | ×1, ×2, ×3 | ×1 to ×4 |
| -------------- | --- | -------------- | ------------- | ---------- |
| 9_             | 2   | 5              | 8             | 11 ✗      |
| 9__            | 3   | 7              | 11 ✗         |            |
| **9___** | 4   | **9 ✓** |               |            |

With five or more digits, ×1 and ×2 alone already give at least 10. So n = 2,
and x has four different nonzero digits starting with 9: 9123 to 9876.

**Count down and stop at the first hit.** Every candidate is x followed by the
five digits of 2x, so a larger x always gives a larger result. The first
pandigital found from the top is the maximum, after 550 checks.

This is the digit-count reasoning from [[project-euler-p032]] again: work out
which shapes can add up to 9 digits before testing any numbers.

## A Tighter Bound We Left Out

The digits of 2x rule out most of the range from 9123 to 9876:

1. **x < 9500.** 2x starts with 18 or 19. The 9 is already used, so it must be
   18.
2. **x < 9400.** For x from 9400 to 9499, 2x runs from 18800 to 18998, so its
   third digit is 8 or 9. Both are already used.
3. **x ≤ 9376.** The 9, 1, and 8 are taken, so the other three digits of x come
   from 2 to 7. The largest such number below 9400 is 9376.

Starting there would take 50 checks instead of 550. The search already runs in
about 3 µs, so the code keeps the simpler range.

## Every Number That Works

Only 18 values of x give a pandigital:

| n      | x                                                                                |
| ------ | -------------------------------------------------------------------------------- |
| 1 to 9 | 1                                                                                |
| 1 to 5 | 9                                                                                |
| 1 to 3 | 192, 219, 273, 327                                                               |
| 1 to 2 | 6729, 6792, 6927, 7269, 7293, 7329, 7692, 7923, 7932, 9267, 9273, **9327** |

The top four results all start with 9:

```text
9327 -> 932718654
9273 -> 927318546
9267 -> 926718534
   9 -> 918273645
```

## Rust Implementation

The joining and the check ([p038.rs](../../project_euler/src/problems/p038.rs)):

```rust
let mut joined = x;
let mut n = 2;
while joined < 100_000_000 {
    let product = x * n;
    joined = joined * 10u64.pow(product.ilog10() + 1) + product;
    n += 1;
}
is_pandigital_1_9(&[joined]).then_some(joined)
```

- **Joining without strings:** `ilog10() + 1` is the number of digits in
  `product`. Multiplying by that power of ten makes room for it.
- **No separate length check:** the loop stops at 9 digits or more. With 10 or
  more, some digit must repeat or be 0, so the pandigital check rejects it.

The search is one line, with the problem's own example as the fallback:

```rust
(9123..=9876).rev().find_map(pandigital_multiple).unwrap_or(918_273_645)
```

**Shared code:** `is_pandigital_1_9` was written for P32 and moved to
[digits.rs](../../project_euler/src/utils/digits.rs) once a second problem
needed it.

| Search                 | Numbers checked | Time (release) |
| ---------------------- | --------------- | -------------- |
| 9876 downwards         | 550             | ~3.4 µs       |
| Every x from 1 to 9999 | 9,999           | ~75 µs        |

The test `test_matches_full_search` runs the full version and checks that both
give the same maximum.

## Answer

9327 × 1 = 9327 and 9327 × 2 = 18654, giving **932718654**.

## The Pattern to Reuse

When a problem hands you a valid answer, treat it as a lower bound and ask what
could possibly beat it. Then search from the largest candidate down, so the
first hit is the answer.

## Links

- [[project-euler-p032]]: pandigital products, same digit-count reasoning
- [[project-euler-p037]]: previous problem
- [[combinatorics-fundamentals]]: counting arrangements of digits
- [[order-of-magnitude]]: how many digits a product has
- [Pandigital Number (Wikipedia)](https://en.wikipedia.org/wiki/Pandigital_number)
