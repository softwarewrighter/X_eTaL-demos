use lfsr_web::micro::{core, grouped, maximal, program, run, text_lit, Ask, SOURCE, WIDTHS};

fn ask(width: usize, taps: u64, seed: u64, steps: usize, text: &str) -> Ask {
    Ask { width, taps, seed, steps, pick: 0, text: text.into() }
}

/// The Galois step, in Rust.
fn step(taps: u64, s: u64) -> u64 {
    (s >> 1) ^ if s & 1 == 1 { taps } else { 0 }
}

/// The period from `seed`, by stepping until it comes back.
fn period(taps: u64, seed: u64) -> u64 {
    let (mut s, mut k) = (step(taps, seed), 1);
    while s != seed {
        s = step(taps, s);
        k += 1;
    }
    k
}

/// CRC-32 (IEEE, reflected, 0xEDB88320) bit by bit, no table.
fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in bytes {
        c ^= b as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ if c & 1 == 1 { 0xEDB8_8320 } else { 0 };
        }
    }
    !c
}

#[test]
fn the_page_runs_the_command_line_programs_core() {
    assert!(core().starts_with("# -- the register: a Galois linear feedback shift register"));
    assert!(core().contains("u:s_tep := { taps s -> (1 s_hiftRight s) b_itXor taps * 1 b_itAnd s }"));
    assert!(core().contains("crcTable := 8 '{ c -> 3988292384 u:s_tep c } p_ower o_ffsets 256"));
    assert!(core().contains("u:h_ex := "));
    assert!(SOURCE.contains(core()));
    assert!(program(&ask(4, 12, 1, 32, "")).contains(core()));
}

#[test]
fn the_history_is_the_galois_sequence() {
    for (w, seed) in [(4, 1), (8, 1), (8, 200), (16, 44257)] {
        let taps = maximal(w);
        let r = run(&ask(w, taps, seed, 64, "")).unwrap();
        let mut s = seed;
        for (t, &x) in r.states.iter().enumerate() {
            assert_eq!(x, s, "width {w}, step {t}");
            assert_eq!(r.out[t] as u64, s & 1);
            for j in 0..w {
                assert_eq!(r.bits[t * w + j] as u64, s >> (w - 1 - j) & 1);
            }
            s = step(taps, s);
        }
    }
}

#[test]
fn the_wikipedia_16_bit_register_steps_as_published() {
    // Wikipedia's Galois example: taps 0xB400 from 0xACE1 (odd) is shifted to 0x5670 and XORed with the taps: 0xE270.
    let r = run(&ask(16, 0xB400, 0xACE1, 32, "")).unwrap();
    assert_eq!(r.states[1], 0xE270);
}

#[test]
fn maximal_taps_have_period_2_to_the_w_minus_1() {
    for w in WIDTHS {
        let taps = maximal(w);
        assert_eq!(taps >> (w - 1), 1, "width {w}: the top bit is a tap, and nothing above");
        assert_eq!(period(taps, 1), (1 << w) - 1, "width {w}, in Rust");
        let r = run(&ask(w, taps, 1, 32, "")).unwrap();
        assert_eq!(r.period, (1 << w) - 1, "width {w}, in X_eTaL");
        assert_eq!(r.cycles, vec![(1 << w) - 1, 1], "width {w}: every nonzero state, and zero alone");
    }
}

#[test]
fn other_taps_split_the_states_into_cycles() {
    // Every tap mask with the top bit, for 6 bits: X_eTaL's cycles
    // against Rust's, cycle by cycle.
    let w = 6;
    for low in 0..32u64 {
        let taps = 32 | low;
        let mut seen = [false; 64];
        let mut want = Vec::new();
        for s in 0..64 {
            if !seen[s as usize] {
                let mut x = s;
                let mut n = 0;
                loop {
                    seen[x as usize] = true;
                    n += 1;
                    x = step(taps, x);
                    if x == s {
                        break;
                    }
                }
                want.push(n);
            }
        }
        want.sort_unstable_by(|a, b| b.cmp(a));
        let r = run(&ask(w, taps, 5, 32, "")).unwrap();
        assert_eq!(r.cycles, want, "taps {taps}");
        assert_eq!(r.period, period(taps, 5), "taps {taps}");
        assert_eq!(r.cycles.iter().sum::<u64>(), 64);
    }
}

#[test]
fn a_rotation_has_the_necklaces_as_cycles() {
    // Taps 0x8000 alone: no feedback but the bit falling out coming back
    // at the top, a rotation; its cycles are the 4116 binary necklaces of 16.
    let r = run(&ask(16, 0x8000, 1, 32, "")).unwrap();
    assert_eq!(r.cycles.len(), 4116);
    assert_eq!(r.period, 16);
    assert_eq!(grouped(&r.cycles)[0], (16, 4080));
}

#[test]
fn one_step_bit_by_bit() {
    let mut a = ask(8, 0xB8, 1, 32, "");
    a.pick = 0;
    let r = run(&a).unwrap();
    // 00000001: shifted 00000000, the low bit was 1 so the taps 10111000, next 10111000.
    assert_eq!(r.step[0], vec![0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(r.step[1], vec![0; 8]);
    assert_eq!(r.step[2], vec![1, 0, 1, 1, 1, 0, 0, 0]);
    assert_eq!(r.step[3], vec![1, 0, 1, 1, 1, 0, 0, 0]);
    a.pick = 1;
    let r = run(&a).unwrap();
    assert_eq!(r.step[2], vec![0; 8], "an even state takes no taps");
    assert_eq!(r.step[3], vec![0, 1, 0, 1, 1, 1, 0, 0]);
}

#[test]
fn crc32_matches_the_check_value_and_rust() {
    let r = run(&ask(8, 0xB8, 1, 32, "123456789")).unwrap();
    assert_eq!(r.crc, 0xCBF4_3926);
    assert_eq!(r.crc_hex, "CBF43926");
    assert_eq!(r.table, ["00000000", "77073096", "EE0E612C", "990951BA", "076DC419", "706AF48F", "E963A535", "9E6495A3"]);
    for text in ["", "a", "abc", "The quick brown fox jumps over the lazy dog", "say \"hi\" \\ bye", "caf\u{e9} na\u{ef}ve"] {
        let bytes: Vec<u8> = text.chars().map(|c| c as u32 as u8).collect();
        let r = run(&ask(8, 0xB8, 1, 32, text)).unwrap();
        assert_eq!(r.crc, crc32(&bytes) as u64, "{text:?}");
        assert_eq!(r.crc_hex, format!("{:08X}", crc32(&bytes)), "{text:?}");
    }
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
fn text_past_latin_1_is_an_error() {
    assert!(run(&ask(8, 0xB8, 1, 32, "snow \u{2603}")).is_err());
    assert_eq!(text_lit("a\"b\\c\nd"), "\"a\\\"b\\\\c d\"");
}
