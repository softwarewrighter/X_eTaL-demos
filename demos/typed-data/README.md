# Typed data

A table of the Solar System's planets and three of its dwarf planets,
kept in `planets.xtln`, X_eTaL's own notation for data: one column per
field, each with its element type. The program says what table it
expects by giving an example of one (`schema`), and `[]X_GET` reads the
file with that type: field names, element types and ranks must match,
or the read is an error naming the file, the entry and what differs,
never a wrong answer later. Then a pipeline written in pipeline order
with `t_hen` derives Kepler's ratio P^2 / a^3, sorts by distance, keeps
the planets and draws a bar chart of their periods. The ratio comes out
about 1 for every body, rocky, giant or dwarf: Kepler's third law.

The page reads the same table from text you can edit (`[]X_READ`, the
same rules in memory, since the browser has no files) and plots every
body on log-log axes, where the law is a straight line of slope 3/2.
Break a type in the text (a word where a number goes, `2439.7` in the
Int column, a field renamed) and the page shows X_eTaL's error and keeps
the last table that read.

Live: [Typed data](https://softwarewrighter.github.io/X_eTaL-demos/typed-data/)

[![Typed data: the live page](screenshot.png)](https://softwarewrighter.github.io/X_eTaL-demos/typed-data/)

## The program

The core of `typed-data.xtl`, which the live page runs (the stages
abridged here; the file has them in full):

```
schema := (("name", "" ""), ("kind", "" ""), ("au", 0.0 0.0), ("years", 0.0 0.0), ("radiusKm", 0 0))
u:w_ithRatio := { ((nk, n), (kk, k), (ak, a), (pk, p), (rk, r)) -> ((nk, n), ..., ("ratio", (p * p) / a * a * a)) }
u:b_yDistance := { t -> (g_rade u:a_u t) u:r_ows t }
u:p_lanets := { t -> (w_here n_ot (u:k_ind t) m_ember? e_nclose "dwarf") u:r_ows t }
u:p_repared := { t -> 'u:w_ithRatio 'u:b_yDistance t_hen t }
u:p_ipeline := { t -> 'u:p_repared 'u:p_lanets t_hen t }
```

and after it, the command line's own part:

```
body := ("planets.xtln", "body") []X_GET schema
'u:p_ipeline 'u:c_hart t_hen body
```

It prints every body with its ratio, the chart, and one line per kind:

```
Mercury|####                               0.2408
Venus  |########                           0.6152
Earth  |##########                         1.0
Mars   |#############                      1.8809
Jupiter|#####################              11.862
Saturn |#########################          29.457
Uranus |##############################     84.011
Neptune|#################################  164.79
rocky  4  1.0
dwarf  3  0.9993
giant  4  0.9992
```

## How it works

| Part | Code | Shape | What it is |
| ---- | ---- | ----- | ---------- |
| the schema | `schema` | 5 fields | an example table: its field names and types (`Box Char`, `Float`, `Int`), never its values |
| read | `("planets.xtln", "body") []X_GET schema` | 11 5 | the entry `body`, checked against the schema's type when the program runs |
| derive | `u:w_ithRatio body` | 11 6 | a sixth column, `(p * p) / a * a * a`, every row at once |
| sort | `u:b_yDistance` | 11 6 | `g_rade` of the distances, then every column selected by it (`u:r_ows`) |
| filter | `u:p_lanets` | 8 6 | `w_here` the kind is not `dwarf`, then `u:r_ows` again |
| chart | `u:c_hart` | 8 n | names, a rule and bars side by side (`c_at_2`): ten characters a decade of period |
| group | `u:g_roups` | 3 3 | `u_nique` kinds, a kinds-by-bodies mask (`t_able`), its row sums and an inner product for the means |

A table is a tuple of `("name", column)` pairs (a convention of the
notation, not a new type), so a stage takes it apart with a tuple
pattern and builds the next one; `t_hen` chains the stages left to
right, `'f 'g t_hen x` being g applied to f applied to x.

Where the types are checked:

- **The type is fixed where the program is compiled.** `schema`'s type
  is known before anything runs, and `[]X_GET` reads with it. In a
  function that takes an example of any type there, the use is refused
  before the program runs (`wrong/anytype.xtl`; its first line never
  prints):

  ```
  error[xtln-type]: []X_GET reads a value of type a, not known where the program is compiled: use it where the type is fixed (at the top level, or in a function whose type gives it)
  ```

- **The file is checked against it when the program runs,** at the
  read, before any stage sees the data. The program reads three wrong
  copies of the table from `wrong/`, trapping each error (`[]T_RAP`) to
  print its code and message:

  ```
  matches the schema
  xtln-type: wrong/radius-float.xtln: entry `body`: the file has type ((Char, Box Char), (Char, Box Char), (Char, Float), (Char, Float), (Char, Float)), the program reads ((Char, Box Char), (Char, Box Char), (Char, Float), (Char, Float), (Char, Int))
  xtln: wrong/word.xtln:12: expected `)` (or `,` between a tuple's parts)
  xtln-type: wrong/renamed.xtln: entry `body`: the field `period` where the example has `years`
  ```

  `2439.7` makes the radius column Float, where the schema says Int;
  the word `unknown` is not a value at all, so the file does not read;
  `period` is not the field the program named. The column lengths are
  not part of the type: a short column reads, and fails later at the
  first operation joining it to another (`shape-mismatch`).

- **Nothing in the file is run.** The reader accepts only value forms
  (numbers, texts, tuples, `r_eshape` of literals): a function or a
  quad in the data is refused, naming its line.

Three things the table reveals:

- **Kepler's third law.** P^2 / a^3 is within 0.15% of 1 for all
  eleven bodies, from Mercury at 0.39 AU to Eris at 68: a period in
  years squared is the distance in AU cubed, the same rule for rocky
  planets, giants and dwarfs. Earth's is exactly 1, by the choice of
  units. On the page's log-log plot every body sits on one straight
  line of slope 3/2.
- **Int and Float are different types in data too.** A column written
  `1 2 3` is Int; the schema's `0.0 0.0` asks for Float, so a column of
  whole numbers where Floats belong is refused (the page's tests check
  it), as is one Float among Ints.
- **One check at the door.** Once the read succeeds, every stage is
  ordinary typed code on columns of known types; no stage tests a cell.

The pipeline on this table takes about 3 ms natively.

## Run it

```bash
just run typed-data          # the table, the chart and the groups, and the three refusals
just show typed-data         # the same as a notebook
just serve typed-data        # the web app at http://127.0.0.1:8413/
just test-demo typed-data    # its CLI and browser baselines and the web app's tests
```

The data comes from NASA's planetary fact sheets (the planets) and
JPL's small-body database (Ceres, Pluto, Eris): mean distance (the
orbit's semi-major axis), sidereal period and mean radius, rounded.

## Workarounds

- A stage takes the whole table apart and builds it again, column by
  column (`u:r_ows`): the row macros (`k_eepRows<`, `o_rderRows<`)
  work on a tuple of bare columns, not on the `("name", column)` pairs
  the file's table is made of.

## Why the stages name their argument

The pipeline's named stages are written as functions of their table,
`u:p_repared := { t -> 'u:w_ithRatio 'u:b_yDistance t_hen t }`, not
point-free (`u:p_repared := 'u:w_ithRatio 'u:b_yDistance t_hen`). This
is X_eTaL's rule, not a workaround: only a lambda bound once to a name
is generic, so it takes the table whatever its number types; any other
value, an application such as `'f 'g t_hen` included, has one type, and
at the top level its numbers default to Int, so the point-free stage
would refuse the table's Float columns.
