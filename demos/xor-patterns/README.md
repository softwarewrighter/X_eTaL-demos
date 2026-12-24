# XOR patterns

A picture as one bitwise expression. `y` and `x` are every pixel's row
and column numbers, two n by n matrices; X_eTaL's bitwise operations
(`b_itXor`, `b_itAnd`, `b_itOr`, `s_hiftRight`) work on all their items
at once, like `+`. So `x b_itXor y` is the XOR texture, `0 = y b_itAnd
x` is the Sierpinski triangle, and `t > x b_itXor y` is the PDP-1's
munching squares as t counts up: each picture one line, no loop over
pixels. The page takes any expression in x, y and t, and clicking a
pixel shows its row's and column's bits, as X_eTaL computes them.

Live: [XOR patterns](https://softwarewrighter.github.io/X_eTaL-demos/xor-patterns/)

[![XOR patterns: the live page](screenshot.png)](https://softwarewrighter.github.io/X_eTaL-demos/xor-patterns/)

## The program

The core of `xor-patterns.xtl`, which the live page runs:

```
y := (o_ffsets n) 'l_eft t_able o_ffsets n
x := (o_ffsets n) 'r_ight t_able o_ffsets n
u:b_its := { k v -> 1 b_itAnd v '{ a s -> s s_hiftRight a } t_able r_ev o_ffsets k }
```

and the patterns, one line each:

```
x b_itXor y                          # the XOR texture
0 = y b_itAnd x                      # the Sierpinski triangle
t > x b_itXor y                      # munching squares at time t
1 b_itAnd 3 s_hiftRight x b_itXor y  # one bit of the XOR: 8 by 8 squares
```

## How it works

| Part | Code | Shape | What it is |
| ---- | ---- | ----- | ---------- |
| the rows | `y` | n n | `t_able` pairs every row number with every column number and keeps the left |
| the columns | `x` | n n | the same, keeping the right |
| the pattern | `x b_itXor y` | n n | the bits set in one of the row and column but not both, at every pixel |
| a pixel's bits | `k u:b_its r c` | 2 k | r and c each shifted right by k - 1 down to 0 places (`t_able` again), the lowest bit kept each time |

Three things the pictures reveal:

- **The Sierpinski triangle is Pascal's triangle mod 2.** Row y and
  column x share no bit exactly when the binomial (x + y choose x) is
  odd (Lucas's theorem). The page's tests check this against Pascal's
  triangle built row by row; the program prints row 5, column 10 (0101
  and 1010) as an example: 15 choose 5 is 3003.
- **XOR is addition without the carries.** `x + y` is `x b_itXor y`
  plus twice `x b_itAnd y` (the carried bits); the program checks it at
  all 256 pixels.
- **Munching squares fill evenly.** Along any row, `x b_itXor y` takes
  every value from 0 to n - 1 once (XOR with y is a permutation), so
  at time t each row has exactly t pixels lit; the page's tests check
  it.

Play and the t slider are enabled only for a pattern that uses t
(munching squares, the XOR under a mask t, or any expression you
write with a t in it); the rest do not change with t.

The page draws a 0 / 1 pattern as a mask and any other values on a
color ramp from the smallest to the largest. 256 by 256 (65,536
pixels) takes about 15 ms natively.

## Run it

```bash
just run xor-patterns          # the patterns on a 16 by 16 grid, as characters
just show xor-patterns         # the same as a notebook
just serve xor-patterns        # the web app at http://127.0.0.1:8413/
just test-demo xor-patterns    # its CLI and browser baselines and the web app's tests
```

## Workarounds

None. The bitwise operations landed in X_eTaL at 0502fda8 (B34, the
class Bits); before them, a bit of v was `(v d_iv 2 ^ k) m_od 2`, as
the cellular automata lab still writes a rule's bits.
