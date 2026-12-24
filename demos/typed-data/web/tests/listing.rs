//! The page shows exactly the program X_eTaL runs (micro's `program`,
//! the same text `run` passes to X_eTaL), folding only the data the
//! page wrote in, never a line of the demo's own .xtl.

use microscope::source::lines;
use typed_data_web::micro::{core, program, value_of, DATA};

#[test]
fn the_listing_is_the_program_run_and_folds_only_data() {
    let p = program(value_of(DATA));
    assert!(p.contains(core()), "the program holds the demo's code");
    let folded: Vec<_> = lines(&p).into_iter().filter(|l| l.folded()).collect();
    assert_eq!(folded.len(), 1, "the data text is folded");
    for l in folded {
        let text = &p[l.raw.0..l.raw.1];
        assert!(text.starts_with("text := "), "{}", &text[..text.len().min(60)]);
        assert!(!core().contains(text.trim()));
    }
}
