//! The stages and the part of the program computing each.

use microscope::source::{between, listing, Range};
use yew::Html;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Bytes,
    Classes,
    Histogram,
    Entropy,
    Bits,
    Image,
}

pub const STAGES: [Stage; 6] = [Stage::Bytes, Stage::Classes, Stage::Histogram, Stage::Entropy, Stage::Bits, Stage::Image];

pub fn range(src: &str, stage: Stage) -> Range {
    match stage {
        Stage::Bytes => between(src, "b := ", "v := "),
        Stage::Classes => between(src, "c := ", "c := "),
        Stage::Histogram => between(src, "u:s_tarts := ", "h := "),
        Stage::Entropy => between(src, "u:e_ntropy := ", "e := "),
        Stage::Bits => between(src, "u:b_its := ", "u:b_its := "),
        Stage::Image => between(src, "m := ", "written := "),
    }
}

/// The program X_eTaL ran, exactly, decorated, `focus` highlighted.
pub fn source(program: &str, focus: Stage) -> Html {
    listing(program, range(program, focus))
}
