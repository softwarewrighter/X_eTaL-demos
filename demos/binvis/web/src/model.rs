//! The page's state and what each control does to it.

use std::rc::Rc;
use std::sync::Arc;

use microscope::run::now;
use yew::Reducible;

use crate::micro::{program, run, Ask, Picture, OUT, SAMPLES};
use crate::view::Stage;

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub ask: Ask,
    /// The built-in sample shown, if any (None: a file of your own).
    pub sample: Option<usize>,
    /// The program X_eTaL ran for what is on screen, exactly as run.
    pub program: Rc<String>,
    pub picture: Result<Rc<Picture>, String>,
    pub focus: Stage,
    pub ms: f64,
    pub notice: Option<String>,
}

pub enum Action {
    Sample(usize),
    File(String, Vec<u8>),
    /// Read the image X_eTaL just wrote as the next file.
    Image,
    Pick(usize),
    Focus(Stage),
    Notice(String),
}

impl Model {
    pub fn new() -> Self {
        let s = SAMPLES[0];
        let ask = Ask { name: s.name.into(), bytes: Arc::new(s.bytes.to_vec()), offset: 64 };
        Model {
            ask,
            sample: Some(0),
            program: Rc::new(String::new()),
            picture: Err(String::new()),
            focus: Stage::Classes,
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
            Err(e) => Model { notice: Some(format!("X_eTaL could not run that: {e}")), ..self },
        }
    }

    /// A new file: kept only when X_eTaL ran on it.
    fn open(self, name: String, bytes: Vec<u8>, sample: Option<usize>) -> Self {
        let ask = Ask { name, bytes: Arc::new(bytes), offset: 0 };
        let before = (self.ask.clone(), self.sample);
        let m = Model { ask, sample, ..self }.rerun();
        match m.notice {
            Some(_) => Model { ask: before.0, sample: before.1, ..m },
            None => m,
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
            Action::Sample(i) => {
                let s = SAMPLES[i % SAMPLES.len()];
                m.open(s.name.into(), s.bytes.to_vec(), Some(i))
            }
            Action::File(name, bytes) => m.open(name, bytes, None),
            Action::Image => match m.picture.clone() {
                Ok(p) => m.open(OUT.replace(".bmp", "-written.bmp"), p.image.clone(), None),
                Err(_) => m,
            },
            Action::Pick(o) => {
                let ask = Ask { offset: o.min(m.ask.bytes.len() - 1), ..m.ask.clone() };
                Model { ask, focus: Stage::Bits, ..m }.rerun()
            }
            Action::Focus(s) => Model { focus: s, ..m },
            Action::Notice(n) => Model { notice: Some(n), ..m },
        })
    }
}
