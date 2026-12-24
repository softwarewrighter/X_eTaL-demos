use xor_patterns_web::micro::{binary, bits_of, core, program, run, uses_t, Ask, PRESETS, SOURCE};

fn ask(n: usize, t: usize, formula: &str) -> Ask {
    Ask { n, t, formula: formula.into(), pixel: (5, 10) }
}

#[test]
fn the_page_runs_the_command_line_programs_core() {
    assert!(core().starts_with("# -- the grid: every row paired with every column"));
    assert!(core().contains("y := (o_ffsets n) 'l_eft t_able o_ffsets n"));
    assert!(core().contains("u:b_its := { k v ->"));
    assert!(SOURCE.contains(core()));
    assert!(SOURCE.contains("(1 + 0 = y b_itAnd x) s_elect \".#\""));
    assert!(program(&ask(8, 0, "x b_itXor y")).contains(core()));
}

#[test]
fn xor_matches_the_arithmetic() {
    let p = run(&ask(16, 0, "x b_itXor y")).unwrap();
    for y in 0..16 {
        for x in 0..16 {
            assert_eq!(p.values[y * 16 + x], (x ^ y) as f64);
        }
    }
}

fn binomial_odd(n: u64, k: u64) -> bool {
    // Pascal's triangle mod 2, row by row.
    let mut row = vec![1u8];
    for _ in 0..n {
        let mut next = vec![1u8; row.len() + 1];
        for i in 1..row.len() {
            next[i] = row[i - 1] ^ row[i];
        }
        row = next;
    }
    row[k as usize] == 1
}

#[test]
fn sierpinski_is_pascals_triangle_mod_2() {
    let p = run(&ask(32, 0, "0 = y b_itAnd x")).unwrap();
    for y in 0..32u64 {
        for x in 0..32u64 {
            let v = p.values[(y * 32 + x) as usize];
            assert_eq!(v == 1.0, binomial_odd(x + y, x), "y {y} x {x}");
        }
    }
}

#[test]
fn munching_squares_count_t_values_per_row() {
    // x b_itXor y over a row is a permutation of 0..n-1, so exactly t
    // pixels of each row are below t.
    let p = run(&ask(32, 11, "t > x b_itXor y")).unwrap();
    for row in p.values.chunks(32) {
        assert_eq!(row.iter().sum::<f64>(), 11.0);
    }
}

#[test]
fn the_pixels_bits_come_from_u_bits() {
    let p = run(&ask(16, 0, "x b_itXor y")).unwrap();
    assert_eq!(bits_of(16), 4);
    assert_eq!(p.row_bits, vec![0, 1, 0, 1]);
    assert_eq!(p.col_bits, vec![1, 0, 1, 0]);
    assert_eq!(binary(p.values[5 * 16 + 10], 4), Some(vec![1, 1, 1, 1]));
    assert_eq!(binary(0.5, 4), None);
    assert_eq!(bits_of(256), 8);
}

#[test]
fn every_preset_runs_on_every_size() {
    for n in [32, 64, 128, 256] {
        for p in PRESETS {
            let r = run(&ask(n, n / 3, p.formula));
            assert!(r.is_ok(), "{} at {n}: {:?}", p.name, r.err());
        }
    }
}

#[test]
fn a_bad_pattern_is_an_error() {
    assert!(run(&ask(16, 0, "x b_itXor")).is_err());
    assert!(run(&ask(16, 0, "5")).is_err(), "one number for the whole grid");
}

#[test]
fn only_a_pattern_with_the_word_t_moves() {
    assert!(uses_t("t > x b_itXor y"));
    assert!(uses_t("0 = t b_itAnd x b_itXor y"));
    assert!(uses_t("(t+x) m_od 7"));
    assert!(!uses_t("x b_itXor y"), "the t inside b_itXor is not t");
    assert!(!uses_t("1 b_itAnd 3 s_hiftRight x b_itXor y"));
    assert!(!uses_t("tx + y"));
    let moving: Vec<&str> = PRESETS.iter().filter(|p| uses_t(p.formula)).map(|p| p.name).collect();
    assert_eq!(moving, ["Munching squares", "XOR under a mask t"]);
}

#[test]
fn t_changes_the_picture_only_when_used() {
    let a = run(&ask(32, 3, "t > x b_itXor y")).unwrap();
    let b = run(&ask(32, 9, "t > x b_itXor y")).unwrap();
    assert_ne!(a.values, b.values);
    let c = run(&ask(32, 3, "x b_itXor y")).unwrap();
    let d = run(&ask(32, 9, "x b_itXor y")).unwrap();
    assert_eq!(c.values, d.values);
}
