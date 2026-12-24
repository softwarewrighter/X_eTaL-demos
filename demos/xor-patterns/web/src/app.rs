//! The page: the picture, the pattern's expression (a preset or your
//! own), the bits of a picked pixel, and the program X_eTaL ran.

use std::rc::Rc;

use gloo_timers::callback::Interval;
use web_sys::{HtmlInputElement, HtmlSelectElement, KeyboardEvent};
use yew::prelude::*;

use microscope::canvas::Canvas;
use microscope::chrome::{about, chip, footer, header, notice, panel};
use microscope::color::{field, mask};
use microscope::source::code;

use crate::micro::{binary, bits_of, uses_t, Picture, PRESETS, SIZES};
use crate::model::{Action, Model};
use crate::view::{source, Stage, STAGES};

fn act(m: &UseReducerHandle<Model>, a: impl Fn() -> Action + 'static) -> Callback<MouseEvent> {
    let d = m.dispatcher();
    Callback::from(move |_| d.dispatch(a()))
}

/// The pixels: a 0 / 1 pattern as a mask, any other values on a ramp
/// from the smallest to the largest.
pub fn colors(values: &[f64]) -> Vec<u8> {
    if values.iter().all(|&v| v == 0.0 || v == 1.0) {
        return mask(values);
    }
    let lo = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    field(values, lo, if hi > lo { hi } else { lo + 1.0 })
}

fn stage_chip(m: &UseReducerHandle<Model>, s: Stage) -> Html {
    let n = m.ask.n;
    let k = bits_of(n);
    let (name, src, dims, meaning): (&str, String, Vec<usize>, String) = match s {
        Stage::Grid => ("the grid", "y, x".into(), vec![n, n], format!("each pixel's row (y) and column (x), 0 to {}", n - 1)),
        Stage::Pattern => ("the pattern", m.ask.formula.clone(), vec![n, n], "one value per pixel, computed for all at once".into()),
        Stage::Bits => ("one pixel's bits", format!("{k} u:b_its {} {}", m.ask.pixel.0, m.ask.pixel.1), vec![2, k], "the picked row's and column's bits, highest first".into()),
    };
    chip(name, &src, &dims, &meaning, m.focus == s, act(m, move || Action::Focus(s)))
}

fn controls(m: &UseReducerHandle<Model>) -> Html {
    let d = m.dispatcher();
    let preset = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        if let Ok(i) = v.parse() {
            d.dispatch(Action::Preset(i));
        }
    });
    let d = m.dispatcher();
    let size = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        d.dispatch(Action::Size(v.parse().unwrap_or(128)));
    });
    let timed = uses_t(&m.ask.formula);
    let hint = if timed { "t is a number the pattern uses; Play counts it up" } else { "This pattern does not use t: write t in it (for example t > x b_itXor y) to animate it" };
    let d = m.dispatcher();
    let time = Callback::from(move |e: InputEvent| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value();
        d.dispatch(Action::Time(v.parse().unwrap_or(0)));
    });
    html! {
        <div class="controls">
            <select onchange={preset} aria-label="pattern">
                { for PRESETS.iter().enumerate().map(|(i, p)| html! {
                    <option value={i.to_string()} selected={m.preset == Some(i)}>{p.name}</option> }) }
                if m.preset.is_none() { <option value="" selected=true>{"Your own pattern"}</option> }
            </select>
            <select onchange={size} aria-label="size">
                { for SIZES.iter().map(|&n| html! {
                    <option value={n.to_string()} selected={m.ask.n == n}>{format!("{n} by {n}")}</option> }) }
            </select>
            <button onclick={act(m, || Action::TogglePlay)} disabled={!timed} title={hint}>{ if m.playing { "Pause" } else { "Play: t counts up" } }</button>
            <label title={hint}>{"t "}<input type="range" min="0" max={m.ask.n.to_string()} value={m.ask.t.to_string()} oninput={time} disabled={!timed} aria-label="t" /></label>
            <span class="gen">{ if timed { format!("t = {}; ", m.ask.t) } else { String::new() } }{format!("{} pixels; X_eTaL ran in {:.0} ms", m.ask.n * m.ask.n, m.ms)}</span>
        </div>
    }
}

fn formula(m: &UseReducerHandle<Model>) -> Html {
    let d = m.dispatcher();
    let onkeydown = Callback::from(move |e: KeyboardEvent| {
        if e.key() == "Enter" {
            let v = e.target_unchecked_into::<HtmlInputElement>().value();
            d.dispatch(Action::Formula(v));
        }
    });
    let d = m.dispatcher();
    let onchange = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value();
        d.dispatch(Action::Formula(v));
    });
    html! {
        <div class="formula">
            { code("p :=") }
            <input type="text" value={m.ask.formula.clone()} {onkeydown} {onchange} aria-label="pattern expression" spellcheck="false" />
        </div>
    }
}

fn picture(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let d = model.dispatcher();
    let onclick = Some(Callback::from(move |(y, x)| d.dispatch(Action::Pick(y, x))));
    let n = m.ask.n;
    let body = match &m.picture {
        Ok(p) => html! { <Canvas rows={n} cols={n} rgba={Rc::new(colors(&p.values))} mark={Some(m.ask.pixel)} {onclick} class="big" /> },
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    let note = "Each pixel is the expression at its row y and column x. Click a pixel to see its bits. Edit the expression and press Enter: any X_eTaL in x, y and t that gives one number per pixel.";
    panel("The picture:", &format!("p := {}", m.ask.formula), note, m.focus == Stage::Pattern, body)
}

fn bit_row(label: &str, bits: &[u8], class: &str) -> Html {
    html! {
        <tr class={class.to_string()}>
            <th>{label}</th>
            { for bits.iter().map(|&b| html! { <td class={if b == 1 { "one" } else { "" }}>{b}</td> }) }
        </tr>
    }
}

fn inspector(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let (r, c) = m.ask.pixel;
    let n = m.ask.n;
    let k = bits_of(n);
    let body = match &m.picture {
        Ok(p) => {
            let p: &Picture = p;
            let v = p.values[r * n + c];
            let vbits = binary(v, k);
            html! {
                <div>
                    <p>{format!("Pixel row {r}, column {c}: the pattern is {v} there.")}</p>
                    <table class="bits">
                        <tr><th></th>{ for (0..k).rev().map(|i| html! { <th>{format!("{}", 1u64 << i)}</th> }) }</tr>
                        { bit_row(&format!("y = {r}"), &p.row_bits, "") }
                        { bit_row(&format!("x = {c}"), &p.col_bits, "") }
                        { match &vbits { Some(b) => bit_row(&format!("p = {v}"), b, "value"), None => html! {} } }
                    </table>
                    <p class="note">{"The rows y and x are X_eTaL's "}{code(&format!("{k} u:b_its {r} {c}"))}{". Read each column of bits on its own: "}
                        {code("b_itXor")}{" sets a bit where exactly one of y and x has it, "}{code("b_itAnd")}{" where both do, "}{code("b_itOr")}{" where either does. No bit carries into the next column, unlike "}{code("+")}{"."}</p>
                    <p class="note">{"The Sierpinski triangle is the pixels where y and x share no bit: exactly where the binomial (x + y choose x), Pascal's triangle, is odd (Lucas's theorem)."}</p>
                </div>
            }
        }
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    panel("One pixel, bit by bit:", &format!("{k} u:b_its {r} {c}"), "", m.focus == Stage::Bits, body)
}

#[function_component(App)]
pub fn app() -> Html {
    let model = use_reducer(Model::new);
    {
        let d = model.dispatcher();
        use_effect_with(model.playing, move |&playing| {
            let timer = playing.then(|| Interval::new(90, move || d.dispatch(Action::Tick)));
            move || drop(timer)
        });
    }
    html! {
        <>
        <header>
            { header("XOR patterns", "A picture as one bitwise expression. y and x are every pixel's row and column numbers; b_itXor, b_itAnd and b_itOr work on all of them at once, like +, and give the XOR texture, the Sierpinski triangle and the PDP-1's munching squares, each in one line.", about(include_str!("../../demo.toml"))) }
            <nav class="timeline">{ for STAGES.iter().map(|&s| stage_chip(&model, s)) }</nav>
            { controls(&model) }
            { formula(&model) }
            { notice(&model.notice) }
        </header>
        <main>
            <div class="layout even">
                <div class="col">{ picture(&model) }</div>
                <div class="col">
                    { inspector(&model) }
                    <section class="panel code">
                        <h2>{"The program"}</h2>
                        <p class="note">{"Exactly the program X_eTaL ran in your browser: n and t (written in by the page), the core of xor-patterns.xtl, your pattern and the lines that print it and the picked pixel's bits. The stage you pick is highlighted."}</p>
                        { source(&model.program, model.focus) }
                    </section>
                </div>
            </div>
        </main>
        { footer() }
        </>
    }
}
