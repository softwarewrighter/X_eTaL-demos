//! The stages and the part of the program computing each.

use microscope::source::{between, listing, Range};
use yew::Html;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Grid,
    Pattern,
    Bits,
}

pub const STAGES: [Stage; 3] = [Stage::Grid, Stage::Pattern, Stage::Bits];

pub fn range(src: &str, stage: Stage) -> Range {
    match stage {
        Stage::Grid => between(src, "y := ", "x := "),
        Stage::Pattern => between(src, "p := ", "r_avel p"),
        Stage::Bits => between(src, "u:b_its := ", "u:b_its := "),
    }
}

/// The program X_eTaL ran, exactly, decorated, `focus` highlighted.
pub fn source(program: &str, focus: Stage) -> Html {
    listing(program, range(program, focus))
}
