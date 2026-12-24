//! The page keeps the last table that read when the data text does not.

use std::rc::Rc;

use typed_data_web::model::{Action, Model};
use yew::Reducible;

#[test]
fn a_type_error_keeps_the_last_good_table_and_says_why() {
    let m = Rc::new(Model::new());
    assert!(m.result.is_ok() && m.notice.is_none());
    let program = m.program.clone();
    let bad = m.clone().reduce(Action::Preset(1));
    assert_eq!(bad.result, m.result, "the last good result is kept");
    assert_eq!(bad.program, program, "and the program that made it");
    assert!(bad.notice.as_deref().unwrap().contains("error[xtln-type]"), "{:?}", bad.notice);
    assert!(bad.refused.as_deref().unwrap().contains("the program reads"));
    let good = bad.reduce(Action::Preset(0));
    assert!(good.notice.is_none() && good.refused.is_none());
    let word = good.reduce(Action::Text("(1, x)".into()));
    assert!(word.notice.as_deref().unwrap().contains("error[xtln]"), "{:?}", word.notice);
}
