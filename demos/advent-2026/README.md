# Advent of Code 2026

Days 1 and 2 of [Advent of Code 2026](https://adventofcode.com/2026),
written in X_eTaL after Conor Hoekstra's TinyAPL solutions
([codereport.github.io/Advent-of-Code-2026](https://codereport.github.io/Advent-of-Code-2026/)).
Each part is one expression over the whole input. Command line only:
there is no page.

Every player's puzzle input is generated for them, and so is their
answer, so each day runs here on a small sample written inline in
`advent-2026.xtl`, with its answers worked by hand. Paste your own
input in its place (`numbers` for day 1, `colors` for day 2).

## Day 1: the most and the least frequent numbers

TinyAPL, part 1 then part 2 (the code with its glyphs is in
[`tinyapl.txt`](tinyapl.txt)):

![Day 1 in TinyAPL](tinyapl-day1.png)

TinyAPL's histogram counts how often each number 1, 2, ... occurs;
grade down (part 1) or grade up (part 2) orders the numbers by count,
take keeps three and a product reduction multiplies them; in part 2
the counts of 0 are replaced by infinity first, so numbers that never
occur go last. In X_eTaL, as it is drawn (the pictures in this page
are made from `advent-2026.xtl` by `just code-images advent-2026`; the
program file holds the same code as typed, in ASCII):

<img src="xetal-day1.png" alt="Day 1 in X_eTaL: the sample, counts, most and least" width="678">

| TinyAPL | X_eTaL | Why |
| ------- | ------ | --- |
| histogram | <img src="xetal-histogram.png" alt="counts: each number against every item, summed" height="40"> | each number 1 to the largest against every item, each row summed |
| grade down | <img src="xetal-grade-down.png" alt="grade of the negation" height="40"> | the grade of the negated counts; both are stable, so ties go to the smaller number |
| zero counts to infinity | <img src="xetal-infinity.png" alt="zero counts made larger than any count" height="40"> | X_eTaL's Ints have no infinity: a count larger than any real one does the same |
| take three, product | <img src="xetal-take-product.png" alt="take three, times reduce" height="40"> | the same |

On the sample `3 1 4 1 5 9 2 6 5 3 5`: the counts are
`2 1 2 1 3 1 0 0 1`, part 1 is 5 x 1 x 3 = 15 and part 2 is
2 x 4 x 6 = 48.

## Day 2: steps round a wheel of six colors

TinyAPL:

![Day 2 in TinyAPL](tinyapl-day2.png)

Index-of places each letter on the wheel r o y g b v (1 to 6), a 0
joined in front starts before r, subtraction on adjacent pairs gives
each place minus the next, and 6 minus that modulo 6 is the steps
forward to the next letter, 1 to 6 (the same color again is a full
turn). Part 2 first regroups the letters in the order r v b g y o:
counting each letter of `t` in the input and replicating `t` by
those counts gives the input sorted by each letter's place in `t`. In
X_eTaL:

<img src="xetal-day2.png" alt="Day 2 in X_eTaL: the sample, the wheel, steps and regrouped" width="702">

On the sample `roygbvvr`: part 1 is six single steps, a full turn
from v to v and one step from v to r, 13; regrouped it is `rrvvbgyo`,
and part 2 is 38.

## How the TinyAPL was read

TinyAPL's own source settles what each glyph does here
([RubenVerg/tinyapl](https://github.com/RubenVerg/tinyapl), branch
beta): one glyph is the histogram with one argument (the inverse of
where) and a count with two (each item of the left counted in the
right); on adjacent pairs applies a function to each item and the next,
the earlier on the left; at with two arrays replaces the items equal
to its right operand; a train is built three tines at a time from the
right, and a middle dot is an empty tine. TinyAPL counts from 1, as
X_eTaL does. [`tinyapl.txt`](tinyapl.txt) lists each glyph with its
meaning.

## Run it

```bash
just run advent-2026          # run the program
just show advent-2026         # as a notebook: each statement, then its output
just test-demo advent-2026    # its CLI baseline (reg-rs)
just code-images advent-2026  # redraw this page's pictures of the code (images.sh)
```

## Workarounds

None.
