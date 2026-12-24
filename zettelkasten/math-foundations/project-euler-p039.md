# Project Euler Problem 39: Integer Right Triangles

**Solved**: 2026-12-23
**Difficulty**: Level 1 (3%)
**Category**: Number Theory / Geometry

## Problem Summary

For p = 120 there are three right triangles with whole-number sides:
{20, 48, 52}, {24, 45, 51}, and {30, 40, 50}. Find the perimeter p ≤ 1000 that
has the most.

## Starting Point: Problem 9

[[project-euler-p009]] looks for the one triangle with perimeter 1000 by trying
every a and b, since c = p − a − b. Collecting every hit instead of the first,
for every p up to 1000, already answers this problem. It tests about 27.7
million (a, b) pairs, and two facts cut that to about 83 thousand checks.

## Fact 1: b Follows from a

Put c = p − a − b into a² + b² = c²:

```text
a² + b² = (p − a − b)²
a² + b² = p² + a² + b² − 2pa − 2pb + 2ab
0       = p² − 2pa − 2pb + 2ab
2b(p − a) = p(p − 2a)

b = p(p − 2a) / (2(p − a))
```

If the division isn't exact, there is no triangle with that a.

Example with p = 120, a = 30: b = 120 × 60 / 180 = 40, so c = 50.

## Fact 2: p Is Always Even

Squaring keeps a number odd or even, so a² + b² = c² decides whether c is odd:

| a, b      | c    | a + b + c |
| --------- | ---- | --------- |
| both even | even | even      |
| one odd   | odd  | even      |
| both odd  | even | even      |

The last row never happens. An odd square leaves remainder 1 when divided by 4,
so a² + b² would leave 2, but an even square leaves 0. The perimeter is even
either way, so every odd p can be skipped.

## Why 840 Wins

Every whole-number right triangle is a **primitive** one (no common factor)
scaled up by some k. Scaling multiplies the perimeter by k too, so:

> The number of triangles with perimeter p is the number of primitive triangles
> whose perimeter divides p.

For 840 there are eight:

| Primitive    | Perimeter | Scale | Triangle with p = 840 |
| ------------ | --------- | ----- | --------------------- |
| 3, 4, 5      | 12        | ×70  | 210, 280, 350         |
| 5, 12, 13    | 30        | ×28  | 140, 336, 364         |
| 8, 15, 17    | 40        | ×21  | 168, 315, 357         |
| 7, 24, 25    | 56        | ×15  | 105, 360, 375         |
| 20, 21, 29   | 70        | ×12  | 240, 252, 348         |
| 12, 35, 37   | 84        | ×10  | 120, 350, 370         |
| 28, 195, 197 | 420       | ×2   | 56, 390, 394          |
| 40, 399, 401 | 840       | ×1   | 40, 399, 401          |

A number with many divisors has more chances to be hit. 840 = 2³ × 3 × 5 × 7 has
32 divisors, more than any smaller number. This explains the result but doesn't
prove it, because most divisors aren't the perimeter of a primitive triangle.
The search is what proves it.

The runners-up are 720 with 6 triangles, then 420, 660, and 924 with 5 each.

## Rust Implementation

One perimeter ([p039.rs](../../project_euler/src/problems/p039.rs)):

```rust
(1..p / 3)
    .filter_map(|a| {
        let top = p * (p - 2 * a);
        let bottom = 2 * (p - a);
        if !top.is_multiple_of(bottom) {
            return None;
        }
        let b = top / bottom;
        PythagoreanTriplet::new(a, b, p - a - b)
    })
    .collect()
```

- **Reuse:** `PythagoreanTriplet::new` comes from P9. It returns `None` unless
  a < b < c and a² + b² = c², so each triangle is found only once.
- **Why a < p / 3:** a is the shortest side, so three times a must be less than
  the whole perimeter.

Then the best perimeter is a `max_by_key` over the even numbers:

```rust
(2..=limit).step_by(2).max_by_key(|&p| right_triangles(p).len())
```

`max_by_key` returns the last maximum if there is a tie, so a test checks that
840 is the only winner.

| Search                     | Checks       | Time (release) |
| -------------------------- | ------------ | -------------- |
| Two loops, every p         | 27.7 million | ~47.6 ms       |
| Formula for b, even p only | 83 thousand  | ~0.11 ms       |

That is about 400× faster. `test_formula_matches_two_loops` checks that both
versions list the same triangles for every p up to 400.

## A Faster Way We Left Out

[[pythagorean-triplets]] covers Euclid's formula, which generates every primitive
triangle directly, with perimeter 2m(m + n). Only 70 primitive triangles have a
perimeter up to 1000. You could generate those, add 1 to a counter at every
multiple of each perimeter, and read off the largest count.

That is the better choice for a much larger limit. At 1000, the simpler search
already takes about 0.1 ms.

## Answer

**840**, with 8 triangles.

## The Pattern to Reuse

When one unknown can be written in terms of the others, solve for it instead of
looping over it. Each unknown removed this way removes a whole loop.

## Links

- [[project-euler-p009]]: the one triangle with perimeter 1000
- [[project-euler-p038]]: previous problem
- [[pythagorean-triplets]]: primitive triangles and Euclid's formula
- [[divisor-function]]: counting divisors
- [Pythagorean Triple (Wikipedia)](https://en.wikipedia.org/wiki/Pythagorean_triple)
