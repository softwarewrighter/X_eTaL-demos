//! The model: the demo's own X_eTaL program (xor-patterns.xtl), whose
//! core builds y and x (each pixel's row and column) and u:b_its; the
//! page writes in the size n and the time t, then runs one expression
//! in x, y and t over the whole grid.

use microscope::run::{numbers, output, section};

/// The command-line program; the page runs its core with its own n, t
/// and pattern.
pub const SOURCE: &str = include_str!("../../xor-patterns.xtl");

const CORE_START: &str = "# -- the grid: every row paired with every column";
const CORE_END: &str = "# -- end of the core";

pub fn core() -> &'static str {
    section(SOURCE, CORE_START, CORE_END)
}

/// A named pattern and its expression.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub formula: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "XOR texture", formula: "x b_itXor y" },
    Preset { name: "Sierpinski triangle", formula: "0 = y b_itAnd x" },
    Preset { name: "Munching squares", formula: "t > x b_itXor y" },
    Preset { name: "XOR under a mask t", formula: "0 = t b_itAnd x b_itXor y" },
    Preset { name: "OR texture", formula: "x b_itOr y" },
    Preset { name: "One bit of the XOR", formula: "1 b_itAnd 3 s_hiftRight x b_itXor y" },
    Preset { name: "XOR, mod 9", formula: "(x b_itXor y) m_od 9" },
    Preset { name: "A bit of the product", formula: "0 = 32 b_itAnd x * y" },
];

/// Whether the expression uses t: a word t on its own, not the letter
/// inside a name such as b_itXor. Only then do Play and the t slider
/// change the picture.
pub fn uses_t(formula: &str) -> bool {
    formula.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == "t")
}

/// The grid sizes the page offers (powers of two, so the XOR of two
/// coordinates is again a coordinate).
pub const SIZES: [usize; 4] = [32, 64, 128, 256];

/// The number of bits in a coordinate of an n by n grid.
pub fn bits_of(n: usize) -> usize {
    (usize::BITS - (n.max(2) - 1).leading_zeros()) as usize
}

/// What the page asks for: the grid size, the time, the pattern and the
/// pixel whose bits it shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub n: usize,
    pub t: usize,
    pub formula: String,
    pub pixel: (usize, usize),
}

/// The program for `a`, exactly as run: n and t, the core, the pattern,
/// the line printing it, and the bits of the picked pixel's row and
/// column (u:b_its).
pub fn program(a: &Ask) -> String {
    let f = a.formula.replace(['\n', '\r'], " ");
    let (r, c) = a.pixel;
    format!(
        "n := {}\nt := {}\n{}p := {}\nr_avel p\nr_avel {} u:b_its {r} {c}\n",
        a.n,
        a.t,
        core(),
        f.trim(),
        bits_of(a.n)
    )
}

/// What X_eTaL gave: every pixel's value, and the picked row's and
/// column's bits (highest first).
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub values: Vec<f64>,
    pub row_bits: Vec<u8>,
    pub col_bits: Vec<u8>,
}

pub fn run(a: &Ask) -> Result<Picture, String> {
    let out = output(&program(a), 2)?;
    let values = numbers(&out[0], a.n * a.n)
        .map_err(|e| format!("the pattern must give one number per pixel ({} by {}): {e}", a.n, a.n))?;
    let k = bits_of(a.n);
    let bits: Vec<u8> = numbers(&out[1], 2 * k)?;
    Ok(Picture { values, row_bits: bits[..k].to_vec(), col_bits: bits[k..].to_vec() })
}

/// The value's k lowest bits, highest first, when it is a whole number
/// from 0 to 2^k - 1 (the page writes these, for the inspector).
pub fn binary(v: f64, k: usize) -> Option<Vec<u8>> {
    let fits = v >= 0.0 && v.fract() == 0.0 && v < (1u64 << k) as f64;
    fits.then(|| (0..k).rev().map(|i| ((v as u64 >> i) & 1) as u8).collect())
}
