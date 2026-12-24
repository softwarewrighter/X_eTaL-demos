//! The page's state and what each control does to it.

use std::rc::Rc;

use microscope::run::now;
use yew::Reducible;

use crate::micro::{maximal, program, run, Ask, Run};
use crate::view::Stage;

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub ask: Ask,
    /// The program X_eTaL ran for what is on screen, exactly as run.
    pub program: Rc<String>,
    pub run: Result<Rc<Run>, String>,
    pub focus: Stage,
    pub ms: f64,
    pub notice: Option<String>,
}

pub enum Action {
    /// A width, with its maximal taps.
    Width(usize),
    /// Flip one tap bit (never the top one).
    Tap(usize),
    /// The maximal taps for the width.
    Maximal,
    Seed(u64),
    Steps(usize),
    Pick(usize),
    Text(String),
    Focus(Stage),
}

impl Model {
    pub fn new() -> Self {
        let ask = Ask { width: 8, taps: maximal(8), seed: 1, steps: 64, pick: 0, text: "123456789".into() };
        Model { ask, program: Rc::new(String::new()), run: Err(String::new()), focus: Stage::Step, ms: 0.0, notice: None }.rerun()
    }

    /// Run the asked program; an error keeps the last good result (and
    /// the program that made it) and says what went wrong.
    fn rerun(self) -> Self {
        let t = now();
        match run(&self.ask) {
            Ok(r) => Model { program: Rc::new(program(&self.ask)), run: Ok(Rc::new(r)), ms: now() - t, notice: None, ..self },
            Err(e) if self.run.is_err() => Model { run: Err(e), ..self },
            Err(e) => Model { notice: Some(format!("X_eTaL could not run that: {e}")), ..self },
        }
    }

    fn with(self, ask: Ask) -> Self {
        Model { ask, ..self }.rerun()
    }
}

impl Default for Model {
    fn default() -> Self {
        Model::new()
    }
}

/// The seed kept within the width's 2^w states.
fn fit(seed: u64, w: usize) -> u64 {
    seed & ((1u64 << w) - 1)
}

impl Reducible for Model {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let m = (*self).clone();
        let a = m.ask.clone();
        Rc::new(match action {
            Action::Width(w) => {
                let seed = match fit(a.seed, w) {
                    0 if a.seed != 0 => 1,
                    s => s,
                };
                let ask = Ask { width: w, taps: maximal(w), seed, ..a };
                Model { focus: Stage::Cycles, ..m }.with(ask)
            }
            Action::Tap(i) if i + 1 < a.width => {
                let ask = Ask { taps: a.taps ^ (1 << i), ..a };
                Model { focus: Stage::Step, ..m }.with(ask)
            }
            Action::Tap(_) => m,
            Action::Maximal => {
                let ask = Ask { taps: maximal(a.width), ..a };
                Model { focus: Stage::Cycles, ..m }.with(ask)
            }
            Action::Seed(s) => {
                let ask = Ask { seed: fit(s, a.width), ..a };
                Model { focus: Stage::History, ..m }.with(ask)
            }
            Action::Steps(k) => {
                let ask = Ask { steps: k, pick: a.pick.min(k - 1), ..a };
                Model { focus: Stage::History, ..m }.with(ask)
            }
            Action::Pick(p) => {
                let ask = Ask { pick: p.min(a.steps - 1), ..a };
                Model { focus: Stage::Step, ..m }.with(ask)
            }
            Action::Text(t) => {
                let ask = Ask { text: t, ..a };
                Model { focus: Stage::Crc, ..m }.with(ask)
            }
            Action::Focus(s) => Model { focus: s, ..m },
        })
    }
}
