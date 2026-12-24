//! The page's state and what each control does to it.

use std::rc::Rc;

use microscope::run::now;
use yew::Reducible;

use crate::micro::{program, run, uses_t, Ask, Picture, PRESETS};
use crate::view::Stage;

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub ask: Ask,
    pub preset: Option<usize>,
    /// The program X_eTaL ran for what is on screen, exactly as run.
    pub program: Rc<String>,
    pub picture: Result<Rc<Picture>, String>,
    pub playing: bool,
    pub focus: Stage,
    pub ms: f64,
    pub notice: Option<String>,
}

pub enum Action {
    Preset(usize),
    Formula(String),
    Size(usize),
    Time(usize),
    Pick(usize, usize),
    TogglePlay,
    Tick,
    Focus(Stage),
}

impl Model {
    pub fn new() -> Self {
        let ask = Ask { n: 128, t: 40, formula: PRESETS[0].formula.into(), pixel: (37, 22) };
        Model {
            ask,
            preset: Some(0),
            program: Rc::new(String::new()),
            picture: Err(String::new()),
            playing: false,
            focus: Stage::Pattern,
            ms: 0.0,
            notice: None,
        }
        .rerun()
    }

    /// Run the asked program; an error keeps the last good picture (and
    /// the program that made it) and says what went wrong.
    fn rerun(self) -> Self {
        let t = now();
        match run(&self.ask) {
            Ok(p) => Model { program: Rc::new(program(&self.ask)), picture: Ok(Rc::new(p)), ms: now() - t, notice: None, ..self },
            Err(e) if self.picture.is_err() => Model { picture: Err(e), ..self },
            Err(e) => Model { playing: false, notice: Some(format!("X_eTaL could not run that: {e}")), ..self },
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

impl Reducible for Model {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let m = (*self).clone();
        Rc::new(match action {
            Action::Preset(i) => {
                let p = PRESETS[i % PRESETS.len()];
                let ask = Ask { formula: p.formula.into(), ..m.ask.clone() };
                Model { preset: Some(i), playing: uses_t(p.formula), focus: Stage::Pattern, ..m }.with(ask)
            }
            Action::Formula(f) => {
                let preset = PRESETS.iter().position(|p| p.formula == f.trim());
                let playing = m.playing && uses_t(&f);
                let ask = Ask { formula: f, ..m.ask.clone() };
                Model { preset, playing, focus: Stage::Pattern, ..m }.with(ask)
            }
            Action::Size(n) => {
                let (r, c) = m.ask.pixel;
                let ask = Ask { n, t: m.ask.t % n, pixel: (r.min(n - 1), c.min(n - 1)), ..m.ask.clone() };
                m.with(ask)
            }
            Action::Time(t) => {
                let ask = Ask { t, ..m.ask.clone() };
                m.with(ask)
            }
            Action::Pick(r, c) => {
                let ask = Ask { pixel: (r, c), ..m.ask.clone() };
                Model { focus: Stage::Bits, ..m }.with(ask)
            }
            Action::TogglePlay => Model { playing: !m.playing && uses_t(&m.ask.formula), ..m },
            Action::Tick => {
                let ask = Ask { t: (m.ask.t + 1) % (m.ask.n + 1), ..m.ask.clone() };
                m.with(ask)
            }
            Action::Focus(s) => Model { focus: s, ..m },
        })
    }
}
