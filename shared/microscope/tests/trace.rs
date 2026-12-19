//! X_eTaL's per-operation trace (this repository's ask #13, X_eTaL's
//! D8): a page can list the steps of an evaluation, each with its text
//! and the array it gave, instead of printing chosen arrays with
//! r_avel. Checked here on a neighbor count, as the Life page computes.

#[test]
fn a_page_can_list_each_step_of_an_evaluation() {
    let src = "b := 3 3 r_eshape 0 1 0 0 1 0 0 1 0\nn := (1 o_-_1 b) + -1 o_-_1 b\nn\n";
    let t = xetal_play::trace(src, 1, 100);
    assert_eq!(t.run.err, "");
    let steps: Vec<(&str, &[usize])> = t.steps.iter().map(|s| (s.text.as_str(), s.shape.as_slice())).collect();
    assert_eq!(
        steps,
        vec![
            ("3 3 r_eshape 0 1 0 0 1 0 0 1 0", &[3, 3][..]),
            ("-1 o_-_1 b", &[3, 3][..]),
            ("1 o_-_1 b", &[3, 3][..]),
            ("(1 o_-_1 b) + -1 o_-_1 b", &[3, 3][..]),
        ]
    );
    assert_eq!(t.steps[3].value, "0 2 0\n0 2 0\n0 2 0");
    assert_eq!(t.run.out, "0 2 0\n0 2 0\n0 2 0\n");
}
