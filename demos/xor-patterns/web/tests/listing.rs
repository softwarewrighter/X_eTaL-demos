//! The page shows exactly the program X_eTaL runs (micro's `program`,
//! the same text `run` passes to X_eTaL), folding only the data the
//! page wrote in, never a line of the demo's own .xtl.

use microscope::source::lines;
use xor_patterns_web::micro::{core, program, Ask};

#[test]
fn the_listing_is_the_program_run_and_folds_only_data() {
    let p = program(&Ask { n: 128, t: 40, formula: "x b_itXor y".into(), pixel: (37, 22) });
    assert!(p.contains(core()), "the program holds the demo's code");
    for l in lines(&p).iter().filter(|l| l.folded()) {
        let text = &p[l.raw.0..l.raw.1];
        assert!(!core().contains(text.trim()), "a line of the demo's code is folded: {}", &text[..text.len().min(60)]);
    }
}
