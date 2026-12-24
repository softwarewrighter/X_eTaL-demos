//! The model: the demo's own X_eTaL program (lfsr.xtl), whose core is
//! the register's step, its history, its bits, the cycles of every
//! state at once, and CRC-32 (its table, the checksum, hex). The page
//! writes in the register (width, taps, seed), how many steps to draw,
//! the step to inspect and the text to checksum.

use microscope::run::{numbers, output, section};

/// The command-line program; the page runs its core with its own
/// register and text.
pub const SOURCE: &str = include_str!("../../lfsr.xtl");

const CORE_START: &str = "# -- the register: a Galois linear feedback shift register";
const CORE_END: &str = "# -- end of the core";

pub fn core() -> &'static str {
    section(SOURCE, CORE_START, CORE_END)
}

/// The widths the page offers, 3 to 16 bits.
pub const WIDTHS: std::ops::RangeInclusive<usize> = 3..=16;

/// Maximal taps for each width (as the Galois register's XOR mask,
/// the top bit always set): each register visits all 2^w - 1 nonzero
/// states. Index by width - 3.
pub const MAXIMAL: [u64; 14] = [
    0x6, 0xC, 0x14, 0x30, 0x60, 0xB8, 0x110, 0x240, 0x500, 0xE08, 0x1C80, 0x3802, 0x6000, 0xB400,
];

pub fn maximal(w: usize) -> u64 {
    MAXIMAL[w.clamp(3, 16) - 3]
}

/// How many steps the picture can show.
pub const STEPS: [usize; 4] = [32, 64, 128, 256];

/// What the page asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub width: usize,
    /// The tap mask, bit width - 1 always set (so the step can be undone
    /// and every state lies on a cycle).
    pub taps: u64,
    pub seed: u64,
    pub steps: usize,
    /// The step whose bits the inspector shows, 0 to steps - 1.
    pub pick: usize,
    pub text: String,
}

/// `t` as an X_eTaL text literal: a quote and a backslash escaped, line
/// ends and tabs written as spaces.
pub fn text_lit(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            c if c.is_control() => s.push(' '),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// The program for `a`, exactly as run: the register and the text, the
/// core, and the lines printing the history, its bits, the output
/// stream, one step bit by bit, the seed's period, every cycle's length,
/// the table's first entries and the checksum.
pub fn program(a: &Ask) -> String {
    format!(
        "taps := {}\nseed := {}\nsteps := {}\nw := {}\npick := {}\ntext := {}\n{}\
h := taps u:r_un (steps, seed)\n\
r_avel h\n\
r_avel w u:b_its h\n\
1 b_itAnd h\n\
s := (1 + pick) s_elect h\n\
r_avel w u:b_its s c_at (1 s_hiftRight s) c_at (taps * 1 b_itAnd s) c_at taps u:s_tep s\n\
low := taps u:c_ycles w\n\
'+ r_/ low = (1 + seed) s_elect low\n\
u:s_izes low\n\
r_avel u:h_ex 8 t_ake crcTable\n\
u:c_rc text\n\
u:h_ex u:c_rc text\n",
        a.taps,
        a.seed,
        a.steps,
        a.width,
        a.pick,
        text_lit(&a.text),
        core()
    )
}

/// What X_eTaL gave.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// The register's states, the seed first.
    pub states: Vec<u64>,
    /// Each state's bits, the highest first, a row per state.
    pub bits: Vec<u8>,
    /// The output stream: each state's lowest bit.
    pub out: Vec<u8>,
    /// The picked step, bit by bit: the state, it shifted right, what
    /// is XORed in (the taps or nothing), the next state.
    pub step: [Vec<u8>; 4],
    /// The period from the seed.
    pub period: u64,
    /// Every cycle's length, the longest first.
    pub cycles: Vec<u64>,
    /// CRC-32's table, the first 8 entries in hex.
    pub table: Vec<String>,
    pub crc: u64,
    pub crc_hex: String,
}

pub fn run(a: &Ask) -> Result<Run, String> {
    if let Some(c) = a.text.chars().find(|&c| c as u32 > 255) {
        return Err(format!("the text is checksummed as its character codes, one byte each, so up to 255 (Latin-1); {c:?} is {}", c as u32));
    }
    let w = a.width;
    let out = output(&program(a), 9)?;
    let states: Vec<u64> = numbers(&out[0], a.steps)?;
    let bits: Vec<u8> = numbers(&out[1], a.steps * w)?;
    let stream: Vec<u8> = numbers(&out[2], a.steps)?;
    let st: Vec<u8> = numbers(&out[3], 4 * w)?;
    let step = [st[..w].to_vec(), st[w..2 * w].to_vec(), st[2 * w..3 * w].to_vec(), st[3 * w..].to_vec()];
    let period = numbers::<u64>(&out[4], 1)?[0];
    let cycles: Vec<u64> = out[5].split_whitespace().map(|v| v.parse().map_err(|e| format!("{v}: {e}"))).collect::<Result<_, String>>()?;
    let hex = out[6].trim();
    if hex.len() != 64 {
        return Err(format!("expected 64 hex digits, got {hex:.70}"));
    }
    let table = (0..8).map(|i| hex[8 * i..8 * i + 8].to_string()).collect();
    let crc = numbers::<u64>(&out[7], 1)?[0];
    Ok(Run { states, bits, out: stream, step, period, cycles, table, crc, crc_hex: out[8].trim().to_string() })
}

/// The cycles grouped by length, the longest first: (length, how many).
pub fn grouped(cycles: &[u64]) -> Vec<(u64, usize)> {
    let mut g: Vec<(u64, usize)> = Vec::new();
    for &c in cycles {
        match g.last_mut() {
            Some((l, n)) if *l == c => *n += 1,
            _ => g.push((c, 1)),
        }
    }
    g
}
