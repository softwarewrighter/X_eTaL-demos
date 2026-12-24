# Shift registers

A linear feedback shift register (LFSR) is a few bits stepped by one
rule: shift right one place, and when the bit that falls out is a 1,
flip the tap bits. In X_eTaL that is one line,
`(1 s_hiftRight s) b_itXor taps * 1 b_itAnd s`, and since the bitwise
operations work item by item, like `+`, the same line steps a whole
vector of registers at once. The page draws a register's bits over
time, prints its output stream, and finds the cycle of every one of
its 2^w states at once, so you can see that the right taps visit all
2^w - 1 nonzero states before repeating. The same step with 32 taps
builds CRC-32's table, and the page checksums your text with it.

Live: [Shift registers](https://softwarewrighter.github.io/X_eTaL-demos/lfsr/)

[![Shift registers: the live page](screenshot.png)](https://softwarewrighter.github.io/X_eTaL-demos/lfsr/)

## The program

The core of `lfsr.xtl`, which the live page runs:

```
u:s_tep := { taps s -> (1 s_hiftRight s) b_itXor taps * 1 b_itAnd s }
u:r_un := { taps (k, s) ->
  (_, h) := k '{ (s, h) -> (taps u:s_tep s, h c_at s) } p_ower (s, o_ffsets 0)
  h
}
u:c_ycles := { taps w ->
  all := o_ffsets 2 ^ w
  (_, low) := w '{ (p, l) -> ((1 + p) s_elect p, l m_in (1 + p) s_elect l) } p_ower (taps u:s_tep all, all)
  low
}
crcTable := 8 '{ c -> 3988292384 u:s_tep c } p_ower o_ffsets 256
u:c_rc := { text -> 4294967295 b_itXor '{ b c -> ((1 + 255 b_itAnd c b_itXor b) s_elect crcTable) b_itXor 8 s_hiftRight c } r_/ (r_ev []U_CS text) c_at 4294967295 }
```

plus `u:b_its` (a state's bits as a row), `u:s_izes` (the cycle
lengths) and `u:h_ex` (8 hex digits by `e_ncode` in base 16).

## How it works

| Part | Code | Shape | What it is |
| ---- | ---- | ----- | ---------- |
| one step | `taps u:s_tep s` | like s | every bit moves down one place; when the lowest bit was 1 the taps are XORed in |
| the history | `taps u:r_un (k, s)` | k | `p_ower` over a pair, the state and the states so far |
| every cycle | `taps u:c_ycles w` | 2^w | each state replaced by the smallest state on its cycle |
| the table | `crcTable` | 256 | every byte value stepped 8 times at once, taps 0xEDB88320 |
| the checksum | `u:c_rc text` | scalar | the text's bytes folded through the table by `r_/` |

Three things the program reveals:

- **Maximal taps visit every nonzero state.** With taps 0xB8 an 8-bit
  register comes back to its seed after 255 = 2^8 - 1 steps; with
  0xB400 (Wikipedia's example) a 16-bit one after 65,535. The page
  offers maximal taps for every width from 3 to 16; click a tap bit
  and the states split into several shorter cycles. The top tap is
  always set, so every state has exactly one state before it and all
  states lie on cycles; 0 is always a cycle of its own.
- **Every cycle at once, by pointer doubling.** Stepping all 2^w states
  together gives each state's successor p. Then w rounds of
  `(1 + p) s_elect p` jump each state 2, 4, 8 ... steps ahead, while
  `m_in` keeps the smallest state seen; after w rounds every state has
  looked 2^w steps ahead, around its whole cycle, so the states of one
  cycle share one smallest state. 16 rounds over 65,536 states replace
  65,535 single steps, and give every cycle, not only the seed's. With
  only the top tap the register is a rotation and its cycles are the
  4,116 binary necklaces of 16 bits.
- **CRC-32 is a shift register.** Its table is the same `u:s_tep`, with
  the 32-bit taps 0xEDB88320, run 8 times over the vector of all 256
  byte values. The checksum feeds the text in a byte at a time: XOR
  the byte into the low byte of the register and do its 8 steps in one
  table lookup. The program checks the standard value: CRC-32 of
  `123456789` is CBF43926.

The page's tests check the register against a Rust LFSR, the period
against stepping in Rust for every width, the cycles of every 6-bit
tap mask against Rust's, and CRC-32 against a bit-by-bit Rust CRC-32.
The heaviest page program (16 bits, every one of 65,536 states)
takes about 90 ms natively; 8 bits about 5 ms.

## Run it

```bash
just run lfsr          # a 4-bit register, the periods of widths 3 to 8, the 16-bit cycles, CRC-32
just show lfsr         # the same as a notebook
just serve lfsr        # the web app at http://127.0.0.1:8413/
just test-demo lfsr    # its CLI and browser baselines and the web app's tests
```

## Workarounds

- **No hex literal.** X_eTaL has none, so the taps are written in
  decimal: 0xB400 is 46080 and 0xEDB88320 is 3988292384. The page
  shows them in hex.
- **Text to bytes is Latin-1.** The checksum takes each character's
  code (`[]U_CS`) as one byte, so it is the true CRC-32 for ASCII and
  Latin-1 text; X_eTaL has no UTF-8 encoding to bytes (built in or in
  X_eTaL-libraries), and
  the page refuses a character past 255 rather than checksum the
  wrong bytes.
- **A loop with an early exit.** There is no "until": the CLI finds the
  periods of widths 3 to 8 by running all 255 steps and noting the
  first return, and the page avoids stepping at all by pointer
  doubling.
