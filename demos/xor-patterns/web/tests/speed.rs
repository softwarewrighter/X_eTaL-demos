use xor_patterns_web::micro::{run, Ask, PRESETS};

#[test]
#[ignore = "timing: cargo test --release -- --ignored --nocapture"]
fn timings() {
    for n in [128, 256] {
        for p in PRESETS {
            let t = std::time::Instant::now();
            run(&Ask { n, t: 40, formula: p.formula.into(), pixel: (1, 2) }).unwrap();
            eprintln!("{n}: {}: {:?}", p.name, t.elapsed());
        }
    }
}
