//! The page shows exactly the program X_eTaL runs (micro's `program`,
//! the same text `run` passes to X_eTaL), folding only the data the
//! page wrote in, never a line of the demo's own .xtl.

use microscope::source::lines;
use typed_data_web::micro::{core, program, value_of, DATA};

#[test]
fn the_listing_is_the_program_run_and_folds_only_data() {
    let p = program(value_of(DATA));
    assert!(p.contains(core()), "the program holds the demo's code");
    // The data is a raw string spanning lines, shown as in planets.xtln:
    // a line may be folded only inside it.
    assert!(p.starts_with("text := r#\"("), "{}", &p[..40]);
    let data_end = p.find("\"#\n").expect("the raw string closes");
    assert!(p[..data_end].contains("\"Ceres\""), "quotes need no escapes");
    for l in lines(&p).into_iter().filter(|l| l.folded()) {
        let text = &p[l.raw.0..l.raw.1];
        assert!(l.raw.1 <= data_end + 2, "folded outside the data: {}", &text[..text.len().min(60)]);
        assert!(!core().contains(text.trim()));
    }
}
