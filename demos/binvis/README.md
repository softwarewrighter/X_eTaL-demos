# Bytes as a picture

A file's bytes as a picture. `[]B_GET` reads a file as one Byte
vector, nothing decoded; each byte is drawn as one pixel, 64 to a row,
colored by its class: black for zero, green for control characters and
whitespace, blue for printable ASCII, red for bytes with the high bit
set. A file's structure shows at a glance: text, padding, tables of
numbers, compressed noise and UTF-8 each look different. A 16 by 16
histogram (high nibble down, low nibble across) and the entropy of each
row say what the regions hold, and the program writes the picture as a
real BMP image with `[]B_PUT`, its header built from Ints by shifts and
masks. On the page, pick a file of your own and click a byte to see
its nibbles and bits, as X_eTaL computes them.

Live: [Bytes as a picture](https://softwarewrighter.github.io/X_eTaL-demos/binvis/)

[![Bytes as a picture: the live page](screenshot.png)](https://softwarewrighter.github.io/X_eTaL-demos/binvis/)

## The program

The core of `binvis.xtl`, which the live page runs (its comments and
a few small bindings left out here):

```
b := []B_GET path
v := i_nt b
c := 1 + (b > b_yte 0) + ((b > b_yte 31) * b < b_yte 127) + 2 * i_nt 7 s_hiftRight b
u:s_tarts := { s -> w_here 1 c_at 2 '!= n_wise s }
u:c_ounts := { s -> -2 '- n_wise (u:s_tarts s) c_at 1 + t_ally s }
s := s_ort v
h := (256 r_eshape 0) a_mend (1 + (u:s_tarts s) s_elect s, u:c_ounts s)
u:e_ntropy := { w ->
  p := (u:c_ounts s_ort w) / t_ally w
  '+ r_/ p * (l_og 1 / p) / l_og 2
}
e := 1 'u:e_ntropy r_ank ((n d_iv cols) c_at cols) r_eshape v
```

and the image, a BMP file built byte by byte:

```
u:l_e32 := { x -> b_yte 255 b_itAnd x '{ a s -> s s_hiftRight a } t_able 0 8 16 24 }
pixels := b_yte r_avel 1 'r_ev r_ank (1 + r_ev m) s_elect palette
fields := (54 + size) c_at 0 54 40 c_at cols c_at rows c_at (1 b_itOr 16 s_hiftLeft 24) c_at 0 c_at size c_at 2835 2835 0 0
header := (b_yte []U_CS "BM") c_at r_avel u:l_e32 fields
written := (header c_at pixels) []B_PUT out
```

`sample.bin`, the file it reads, is 4096 bytes in six regions: a
header and zero padding, ASCII text, a run of zeros, a table of 32-bit
little-endian squares, xorshift noise (as compressed or encrypted data
looks), UTF-8 text with Greek, accents and CJK, and every byte value
twice. `make-sample.py` writes it (deterministic; run it again to
remake the file).

## How it works

| Part | Code | Shape | What it is |
| ---- | ---- | ----- | ---------- |
| the bytes | `b := []B_GET path` | n | the file, all of it, a Byte vector (it prints as `0x42`, never as an Int) |
| the classes | `c` | n | two Byte comparisons and the high bit, `7 s_hiftRight b`; a comparison used as a number is an Int, so the classes add up |
| the histogram | `h` | 256 | the bytes sorted; where a neighbor differs a run starts (`2 '!= n_wise`); each run's length goes to its value's place among 256 zeros (`a_mend`) |
| the entropy | `e` | n / 64 | each full 64-byte row: its run lengths over 64 are the probabilities p, and the entropy is the sum of p log2 1/p bits a byte |
| a byte's bits | `8 u:b_its x` | 1 8 | the Byte shifted right by 7 down to 0 places, each time masked by `b_yte 1`; its nibbles are `4 s_hiftRight x` and `(b_yte 15) b_itAnd x` |
| the image | `header c_at pixels` | 54 + 3 rows 64 | a 54-byte BMP header (13 little-endian 32-bit fields cut from Ints by `s_hiftRight` and `b_itAnd 255`), then each row's pixels, bottom row first, blue, green, red |

Three things the picture reveals:

- **Structure shows without parsing.** The header, the text, the
  zero padding, the table of squares (a column pattern of mostly zero
  high bytes every 4), the noise and the UTF-8 (red pairs and triples
  among blue) are plain as six bands, though the program knows nothing
  about any format.
- **Entropy tells noise from text.** A run of zeros has 0 bits a byte;
  English text about 4; the table of squares rises from 1.7 to 3.3 as
  the squares grow; the noise about 5.8, near the 6 bits that 64 bytes
  can hold at most (64 different values); every value once is exactly
  6. The page's tests check each row against the entropy counted in
  Rust.
- **The nibble table is the ASCII table.** With the high nibble down,
  printable ASCII is rows 2 to 7, letters rows 4 to 7; text lights
  those rows, high bytes the bottom half, zeros the top-left corner.

The image is a real file: `file binvis.bmp` says "PC bitmap, Windows
3.x format, 64 x 64 x 24", any image viewer opens it, and the page
shows it with the browser's own BMP decoder. The program reads it back
with `[]B_SIZE` and `[]B_GETR` and rebuilds its width and height from
the bytes with `s_hiftLeft` and `b_itOr`. On the page, "Read the image
it wrote" opens the BMP as the next file: its header, then the pixels'
repeating blue, green, red triples.

The histogram first compared every byte with every value (`'+ r_/ v
'= t_able o_ffsets 256`, n by 256); counting by sorting is five times
faster. A 4 KB file takes about 19 ms natively, 16 KB (the page's
limit) about 61 ms.

## Run it

```bash
just run binvis          # the byte map, histogram and entropy as characters; writes demos/binvis/binvis.bmp
just show binvis         # the same as a notebook
just serve binvis        # the web app at http://127.0.0.1:8413/
just test-demo binvis    # its CLI and browser baselines and the web app's tests
```

The program reads `sample.bin` and writes `binvis.bmp` relative to
where it runs (`just run` runs it in `demos/binvis/`); change `path`
at its top to draw another file.

## Workarounds

- The page puts the file you pick into X_eTaL's file store (memory, in
  the browser) and reads the BMP back from it, through `xetal-store`
  directly (`write_bytes`, `read_bytes`): `xetal-play` offers a page
  only `add_library`, for text. So `[]B_GET` and `[]B_PUT` run
  unchanged in the browser. Asked in `docs/xetal-asks.md`.
- There is no histogram (key, count) built in; the program counts by
  sorting, as above.
