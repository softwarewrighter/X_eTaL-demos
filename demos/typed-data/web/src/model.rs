//! The page's state and what each control does to it.

use std::rc::Rc;

use microscope::run::now;
use yew::Reducible;

use crate::micro::{program, run, value_of, Result, PRESETS};
use crate::view::Stage;

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// The data text as typed (it may not read).
    pub text: String,
    pub preset: Option<usize>,
    /// The program X_eTaL ran for what is on screen, exactly as run.
    pub program: Rc<String>,
    /// What X_eTaL gave for the last data text that read.
    pub result: std::result::Result<Rc<Result>, String>,
    pub focus: Stage,
    pub ms: f64,
    pub notice: Option<String>,
    /// X_eTaL's whole error for the data text, when it did not read.
    pub refused: Option<String>,
}

pub enum Action {
    Preset(usize),
    Text(String),
    Focus(Stage),
}

impl Model {
    pub fn new() -> Self {
        Model {
            text: value_of(PRESETS[0].file).to_string(),
            preset: Some(0),
            program: Rc::new(String::new()),
            result: Err(String::new()),
            focus: Stage::Keep,
            ms: 0.0,
            notice: None,
            refused: None,
        }
        .rerun()
    }

    /// Run the program on the data text; an error keeps the last good
    /// result (and the program that made it) and says what went wrong.
    fn rerun(self) -> Self {
        let t = now();
        match run(&self.text) {
            Ok(r) => {
                let program = Rc::new(program(&self.text));
                Model { program, result: Ok(Rc::new(r)), ms: now() - t, notice: None, refused: None, ..self }
            }
            Err(e) if self.result.is_err() => Model { result: Err(e), ..self },
            Err(e) => {
                let first = e.lines().next().unwrap_or_default();
                let notice = format!("X_eTaL refused the data (the page still shows the last table that read): {first}");
                Model { notice: Some(notice), refused: Some(e), ..self }
            }
        }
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
                let text = value_of(PRESETS[i % PRESETS.len()].file).to_string();
                Model { text, preset: Some(i), ..m }.rerun()
            }
            Action::Text(text) => {
                let preset = PRESETS.iter().position(|p| value_of(p.file) == text.trim_end());
                Model { text, preset, ..m }.rerun()
            }
            Action::Focus(s) => Model { focus: s, ..m },
        })
    }
}
