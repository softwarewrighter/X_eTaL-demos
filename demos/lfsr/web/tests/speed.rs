use lfsr_web::micro::{maximal, run, Ask, STEPS, WIDTHS};

#[test]
#[ignore = "timing: cargo test --release -- --ignored --nocapture"]
fn timings() {
    for w in WIDTHS.filter(|w| [3, 8, 12, 14, 15, 16].contains(w)) {
        for &steps in &[STEPS[1], STEPS[3]] {
            let a = Ask { width: w, taps: maximal(w), seed: 1, steps, pick: 5, text: "The quick brown fox jumps over the lazy dog".into() };
            let t = std::time::Instant::now();
            run(&a).unwrap();
            eprintln!("{w} bits, {steps} steps: {:?}", t.elapsed());
        }
    }
    let t = std::time::Instant::now();
    run(&Ask { width: 16, taps: 0x8000, seed: 1, steps: 256, pick: 0, text: String::new() }).unwrap();
    eprintln!("16 bits, a rotation (4116 cycles): {:?}", t.elapsed());
}
