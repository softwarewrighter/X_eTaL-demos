//! The stages and the part of the program computing each.

use microscope::source::{between, listing, Range};
use yew::Html;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Step,
    History,
    Cycles,
    Table,
    Crc,
}

pub const STAGES: [Stage; 5] = [Stage::Step, Stage::History, Stage::Cycles, Stage::Table, Stage::Crc];

pub fn range(src: &str, stage: Stage) -> Range {
    match stage {
        Stage::Step => between(src, "u:s_tep := ", "u:s_tep := "),
        Stage::History => between(src, "u:r_un := ", "u:b_its := "),
        Stage::Cycles => between(src, "u:c_ycles := ", "r_ev s_ort -2"),
        Stage::Table => between(src, "crcTable := ", "crcTable := "),
        Stage::Crc => between(src, "u:c_rc := ", "u:c_rc := "),
    }
}

/// The program X_eTaL ran, exactly, decorated, `focus` highlighted.
pub fn source(program: &str, focus: Stage) -> Html {
    listing(program, range(program, focus))
}
