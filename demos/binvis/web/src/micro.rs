//! The model: the demo's own X_eTaL program (binvis.xtl), whose core
//! reads a file's bytes with []B_GET, classes and counts them, and
//! writes the byte map as a BMP with []B_PUT. The page puts the file
//! in the store X_eTaL reads (memory, in the browser and natively),
//! runs the core, and reads back what it printed and the image it
//! wrote.

use std::sync::{Arc, Mutex, Once};

use microscope::run::{numbers, output, section};

/// The command-line program; the page runs its core on the file picked.
pub const SOURCE: &str = include_str!("../../binvis.xtl");

const CORE_START: &str = "# -- the bytes: read, classed, counted";
const CORE_END: &str = "# -- end of the core";

pub fn core() -> &'static str {
    section(SOURCE, CORE_START, CORE_END)
}

/// Bytes drawn per row (the core's `cols`).
pub const COLS: usize = 64;
/// The largest file the page reads (256 rows of the map).
pub const MAX_BYTES: usize = 16 * 1024;
/// Where the program writes its image (the core's `out`).
pub const OUT: &str = "binvis.bmp";

/// A file the page offers without asking for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub name: &'static str,
    pub label: &'static str,
    pub bytes: &'static [u8],
}

pub const SAMPLES: &[Sample] = &[
    Sample { name: "sample.bin", label: "sample.bin: a made-up file of six regions", bytes: include_bytes!("../../sample.bin") },
    Sample { name: "binvis.xtl", label: "binvis.xtl: this program's own text", bytes: SOURCE.as_bytes() },
    Sample { name: "make-sample.py", label: "make-sample.py: the script that wrote sample.bin", bytes: include_bytes!("../../make-sample.py") },
];

/// The classes, numbered as the core's `c` numbers them (0 is past the
/// end of the file, in the last row of the map).
pub const CLASSES: [&str; 5] = ["past the end", "zero", "control or whitespace", "printable ASCII", "high bit set"];

/// The core's `palette`, red, green, blue, for 0 (past the end) and
/// each class; the page draws the map in the same colors as the BMP.
pub const PALETTE: [[u8; 3]; 5] = [[48, 48, 56], [0, 0, 0], [64, 200, 96], [80, 140, 255], [240, 70, 60]];

/// The file the program reads, as a name it can be written under: the
/// letters, digits, dots, dashes and underscores of `name`, at most 40.
pub fn file_name(name: &str) -> String {
    let keep: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).take(40).collect();
    if keep.is_empty() || keep == OUT {
        "file.bin".into()
    } else {
        keep
    }
}

/// What the page asks for: the file (its name in the store and its
/// bytes) and the offset of the byte it inspects.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub name: String,
    pub bytes: Arc<Vec<u8>>,
    pub offset: usize,
}

/// The program for `a`, exactly as run: the file's name, the core, and
/// the lines printing what the page draws: the classes, the histogram,
/// the entropy strip, the picked byte (value, high and low nibbles,
/// bits) and how many bytes the image took.
pub fn program(a: &Ask) -> String {
    format!(
        "path := \"{}\"\nout := \"{OUT}\"\n{}o := {}\nx := (1 + o) s_elect b\nr_avel c\nh\nr_avel e\n(i_nt x) c_at (i_nt 4 s_hiftRight x) c_at (i_nt (b_yte 15) b_itAnd x) c_at r_avel 8 u:b_its x\nwritten\n",
        file_name(&a.name),
        core(),
        a.offset
    )
}

/// One byte as X_eTaL saw it: its value, its nibbles and its 8 bits.
#[derive(Clone, Debug, PartialEq)]
pub struct Byte {
    pub value: u8,
    pub high: u8,
    pub low: u8,
    pub bits: Vec<u8>,
}

/// What X_eTaL gave: each byte's class, the histogram, the entropy of
/// each full row, the picked byte, and the image file it wrote.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub classes: Vec<u8>,
    pub histogram: Vec<usize>,
    pub entropy: Vec<f64>,
    pub byte: Byte,
    pub image: Vec<u8>,
}

/// The store X_eTaL reads files from and writes them to: memory, once.
pub fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| xetal_play::install(Arc::new(xetal_play::Memory::default())));
}

pub fn run(a: &Ask) -> Result<Picture, String> {
    let n = a.bytes.len();
    if n == 0 {
        return Err("the file is empty: there are no bytes to draw".into());
    }
    if n > MAX_BYTES {
        return Err(format!("the file has {n} bytes; the page reads at most {MAX_BYTES}"));
    }
    install();
    // One run at a time: the file and the image share the one store.
    static RUN: Mutex<()> = Mutex::new(());
    let _one = RUN.lock().unwrap_or_else(|e| e.into_inner());
    xetal_store::write_bytes(&file_name(&a.name), &a.bytes)?;
    let out = output(&program(a), 5)?;
    let classes = numbers(&out[0], n)?;
    let histogram = numbers(&out[1], 256)?;
    let entropy = numbers(&out[2], n / COLS)?;
    let b: Vec<u8> = numbers(&out[3], 11)?;
    let byte = Byte { value: b[0], high: b[1], low: b[2], bits: b[3..].to_vec() };
    let written: Vec<usize> = numbers(&out[4], 1)?;
    let image = xetal_store::read_bytes(OUT)?;
    if image.len() != written[0] {
        return Err(format!("[]B_PUT said {} bytes, the store holds {}", written[0], image.len()));
    }
    Ok(Picture { classes, histogram, entropy, byte, image })
}

/// The class of a byte by plain arithmetic, for the tests and the
/// legend: 1 zero, 2 control or whitespace, 3 printable, 4 high.
pub fn class_of(v: u8) -> u8 {
    match v {
        0 => 1,
        1..=31 | 127 => 2,
        32..=126 => 3,
        _ => 4,
    }
}

/// The rows of the map for n bytes.
pub fn rows_of(n: usize) -> usize {
    n.div_ceil(COLS)
}

/// The map (classes, COLS a row, the last row padded past the end) and,
/// after a gap of two columns, the entropy strip, six columns wide: a
/// row's entropy from 0 (dark) to 6 bits a byte (bright).
pub const GAP: usize = 2;
pub const STRIP: usize = 6;

pub fn map_rgba(p: &Picture) -> Vec<u8> {
    let rows = rows_of(p.classes.len());
    let width = COLS + GAP + STRIP;
    let mut px = Vec::with_capacity(4 * rows * width);
    for r in 0..rows {
        for col in 0..COLS {
            let c = p.classes.get(r * COLS + col).copied().unwrap_or(0);
            let [red, g, b] = PALETTE[c as usize % PALETTE.len()];
            px.extend_from_slice(&[red, g, b, 255]);
        }
        px.extend(std::iter::repeat_n([0, 0, 0, 0], GAP).flatten());
        let rgb = match p.entropy.get(r) {
            Some(&e) => microscope::color::ramp(&microscope::color::GLOW, e / 6.0),
            None => PALETTE[0],
        };
        for _ in 0..STRIP {
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    px
}

/// The histogram as a 16 by 16 heat map (high nibble down, low across),
/// on a log scale so a single byte still shows.
pub fn histogram_rgba(h: &[usize]) -> Vec<u8> {
    let logs: Vec<f64> = h.iter().map(|&c| ((c as f64) + 1.0).log2()).collect();
    let top = logs.iter().cloned().fold(1.0, f64::max);
    microscope::color::field(&logs, 0.0, top)
}

/// The image as a data URL, for an <img>: the browser decodes the BMP
/// X_eTaL wrote.
pub fn data_url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::from("data:image/bmp;base64,");
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}
