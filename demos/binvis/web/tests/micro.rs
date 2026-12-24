use std::sync::Arc;

use binvis_web::micro::{class_of, core, data_url, file_name, map_rgba, program, rows_of, run, Ask, COLS, GAP, OUT, PALETTE, SAMPLES, SOURCE, STRIP};

fn ask(name: &str, bytes: &[u8], offset: usize) -> Ask {
    Ask { name: name.into(), bytes: Arc::new(bytes.to_vec()), offset }
}

fn sample() -> &'static [u8] {
    SAMPLES[0].bytes
}

/// Shannon entropy in bits a byte, by counting.
fn entropy(w: &[u8]) -> f64 {
    let mut count = [0usize; 256];
    for &b in w {
        count[b as usize] += 1;
    }
    let n = w.len() as f64;
    count.iter().filter(|&&c| c > 0).map(|&c| c as f64 / n).map(|p| -p * p.log2()).sum()
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

#[test]
fn the_page_runs_the_command_line_programs_core() {
    assert!(core().starts_with("# -- the bytes: read, classed, counted"));
    assert!(core().contains("b := []B_GET path"));
    assert!(core().contains("written := (header c_at pixels) []B_PUT out"));
    assert!(SOURCE.contains(core()));
    assert!(program(&ask("sample.bin", sample(), 0)).contains(core()));
    assert_eq!(sample().len(), 4096);
}

#[test]
fn classes_match_the_arithmetic() {
    let p = run(&ask("sample.bin", sample(), 0)).unwrap();
    assert_eq!(p.classes.len(), 4096);
    for (i, (&c, &b)) in p.classes.iter().zip(sample()).enumerate() {
        assert_eq!(c, class_of(b), "offset {i}, byte {b}");
    }
    // Every byte value once, in order: each class's boundaries.
    let all: Vec<u8> = (0..=255).collect();
    let p = run(&ask("all.bin", &all, 0)).unwrap();
    let want: Vec<u8> = all.iter().map(|&b| class_of(b)).collect();
    assert_eq!(p.classes, want);
    assert_eq!((p.classes[0], p.classes[31], p.classes[32], p.classes[126], p.classes[127], p.classes[128]), (1, 2, 3, 3, 2, 4));
}

#[test]
fn the_histogram_counts_every_byte_once() {
    let p = run(&ask("sample.bin", sample(), 0)).unwrap();
    assert_eq!(p.histogram.iter().sum::<usize>(), 4096);
    for (v, &count) in p.histogram.iter().enumerate() {
        assert_eq!(count, sample().iter().filter(|&&b| b as usize == v).count(), "value {v}");
    }
}

#[test]
fn entropy_is_counted_per_row_within_its_bounds() {
    let p = run(&ask("sample.bin", sample(), 0)).unwrap();
    assert_eq!(p.entropy.len(), 64);
    for (r, &e) in p.entropy.iter().enumerate() {
        assert!((0.0..=6.0 + 1e-9).contains(&e), "row {r}: {e}");
        assert!((e - entropy(&sample()[r * 64..r * 64 + 64])).abs() < 1e-9, "row {r}");
    }
    // A run of zeros has none, 64 different values the most, 6 bits.
    assert!(p.entropy[20].abs() < 1e-12);
    assert!((p.entropy[56] - 6.0).abs() < 1e-12);
    // 8 bits a byte is the bound of 256 different values.
    assert!(entropy(&(0..=255).collect::<Vec<u8>>()) <= 8.0 + 1e-9);
}

#[test]
fn the_picked_byte_comes_from_bits_and_nibbles() {
    let p = run(&ask("sample.bin", sample(), 3784)).unwrap();
    assert_eq!(sample()[3784], 0xc8);
    assert_eq!((p.byte.value, p.byte.high, p.byte.low), (0xc8, 0xc, 0x8));
    assert_eq!(p.byte.bits, vec![1, 1, 0, 0, 1, 0, 0, 0]);
    let p = run(&ask("sample.bin", sample(), 64)).unwrap();
    assert_eq!((p.byte.value, p.byte.high, p.byte.low), (b'B', 4, 2));
    assert_eq!(p.byte.bits, vec![0, 1, 0, 0, 0, 0, 1, 0]);
}

#[test]
fn the_image_is_a_bmp_of_the_class_map() {
    let p = run(&ask("sample.bin", sample(), 0)).unwrap();
    let b = &p.image;
    assert_eq!(&b[..2], b"BM");
    assert_eq!(le32(b, 2) as usize, b.len());
    assert_eq!(b.len(), 54 + 3 * 64 * 64);
    assert_eq!((le32(b, 10), le32(b, 14), le32(b, 18), le32(b, 22)), (54, 40, 64, 64));
    assert_eq!((u16::from_le_bytes([b[26], b[27]]), u16::from_le_bytes([b[28], b[29]])), (1, 24));
    assert_eq!(le32(b, 34) as usize, 3 * 64 * 64);
    // Rows bottom first, each pixel blue, green, red.
    for (i, &c) in p.classes.iter().enumerate() {
        let (r, col) = (i / 64, i % 64);
        let at = 54 + 3 * ((63 - r) * 64 + col);
        let [red, g, bl] = PALETTE[c as usize];
        assert_eq!(&b[at..at + 3], &[bl, g, red], "byte {i}");
    }
}

#[test]
fn a_short_last_row_is_padded_past_the_end() {
    let bytes: Vec<u8> = (0..100u32).map(|i| (i * 7 % 256) as u8).collect();
    let p = run(&ask("short.bin", &bytes, 99)).unwrap();
    assert_eq!(rows_of(100), 2);
    assert_eq!(p.entropy.len(), 1, "only the full row has an entropy");
    assert_eq!(p.image.len(), 54 + 3 * 2 * 64);
    // Row 1 is the image's bottom row; offset 100 on is past the end.
    let at = 54 + 3 * 64; // the image's top row (its second) is map row 0
    let [r, g, b] = PALETTE[class_of(bytes[0]) as usize];
    assert_eq!(&p.image[at..at + 3], &[b, g, r]);
    let past = 54 + 3 * (100 - 64);
    let [r, g, b] = PALETTE[0];
    assert_eq!(&p.image[past..past + 3], &[b, g, r]);
    let px = map_rgba(&p);
    assert_eq!(px.len(), 4 * 2 * (COLS + GAP + STRIP));
}

#[test]
fn a_tiny_file_has_no_full_row() {
    let p = run(&ask("tiny.txt", b"hi\n", 2)).unwrap();
    assert_eq!(p.classes, vec![3, 3, 2]);
    assert!(p.entropy.is_empty());
    assert_eq!(p.byte.value, b'\n');
}

#[test]
fn every_sample_runs_and_its_image_reads_back() {
    for s in SAMPLES {
        let p = run(&ask(s.name, s.bytes, 0));
        assert!(p.is_ok(), "{}: {:?}", s.name, p.err());
    }
    // The image X_eTaL wrote, read as a file in turn.
    let p = run(&ask("sample.bin", sample(), 0)).unwrap();
    let q = run(&ask("binvis-written.bmp", &p.image, 0)).unwrap();
    assert_eq!(q.classes.len(), p.image.len());
}

#[test]
fn files_the_page_refuses() {
    assert!(run(&ask("empty", b"", 0)).is_err());
    assert!(run(&ask("big", &vec![0u8; 16 * 1024 + 1], 0)).is_err());
    assert_eq!(file_name("my file (1).png"), "myfile1.png");
    assert_eq!(file_name("\"; []B_PUT"), "B_PUT");
    assert_eq!(file_name("***"), "file.bin");
    assert_eq!(file_name(OUT), "file.bin");
}

#[test]
fn the_data_url_is_base64() {
    assert_eq!(data_url(b"Man"), "data:image/bmp;base64,TWFu");
    assert_eq!(data_url(b"Ma"), "data:image/bmp;base64,TWE=");
    assert_eq!(data_url(b"M"), "data:image/bmp;base64,TQ==");
}
