//! The stages and the part of the program computing each.

use microscope::source::{between, listing, Range};
use yew::Html;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Read,
    Ratio,
    Sort,
    Keep,
    Chart,
    Groups,
}

pub const STAGES: [Stage; 6] = [Stage::Read, Stage::Ratio, Stage::Sort, Stage::Keep, Stage::Chart, Stage::Groups];

pub fn range(src: &str, stage: Stage) -> Range {
    match stage {
        Stage::Read => between(src, "schema := ", "body := text []X_READ schema"),
        Stage::Ratio => between(src, "u:w_ithRatio := ", "u:w_ithRatio := "),
        Stage::Sort => between(src, "u:b_yDistance := ", "u:b_yDistance := "),
        Stage::Keep => between(src, "u:p_lanets := ", "u:p_lanets := "),
        Stage::Chart => between(src, "u:c_hart := ", "u:c_hart := "),
        Stage::Groups => between(src, "u:g_roups := ", "u:g_roups := "),
    }
}

/// The program X_eTaL ran, exactly, decorated, `focus` highlighted.
pub fn source(program: &str, focus: Stage) -> Html {
    listing(program, range(program, focus))
}
