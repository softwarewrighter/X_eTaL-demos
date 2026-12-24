//! The page: the register's bits over time (pick the width, the taps
//! and the seed), its output stream, its period and cycles, one step
//! bit by bit, CRC-32 of your text, and the program X_eTaL ran.

use std::rc::Rc;

use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use microscope::canvas::Canvas;
use microscope::chrome::{about, chip, footer, header, notice, panel};
use microscope::source::code;

use crate::micro::{grouped, maximal, Run, STEPS, WIDTHS};
use crate::model::{Action, Model};
use crate::view::{source, Stage, STAGES};

fn act(m: &UseReducerHandle<Model>, a: impl Fn() -> Action + 'static) -> Callback<MouseEvent> {
    let d = m.dispatcher();
    Callback::from(move |_| d.dispatch(a()))
}

/// The bits over time: a row per bit (the highest at the top), a column
/// per step. Tap rows are tinted violet, the picked step orange.
pub fn colors(bits: &[u8], w: usize, steps: usize, taps: u64, pick: usize) -> Vec<u8> {
    let mut px = Vec::with_capacity(4 * w * steps);
    for r in 0..w {
        let tap = taps >> (w - 1 - r) & 1 == 1;
        for t in 0..steps {
            let on = bits[t * w + r] == 1;
            let rgb: [u8; 3] = match (t == pick, tap, on) {
                (true, _, true) => [196, 90, 20],
                (true, _, false) => [255, 214, 170],
                (false, true, true) => [88, 44, 160],
                (false, true, false) => [236, 226, 255],
                (false, false, true) => [24, 20, 48],
                (false, false, false) => [250, 248, 255],
            };
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    px
}

fn hex(v: u64, w: usize) -> String {
    format!("0x{v:0width$X}", width = w.div_ceil(4))
}

fn stage_chip(m: &UseReducerHandle<Model>, s: Stage) -> Html {
    let a = &m.ask;
    let (name, src, dims, meaning): (&str, String, Vec<usize>, String) = match s {
        Stage::Step => ("one step", "taps u:s_tep s".into(), vec![], "the next state: shift right, and XOR the taps in when the lowest bit was 1".into()),
        Stage::History => ("the history", "taps u:r_un (steps, seed)".into(), vec![a.steps], format!("the first {} states from the seed", a.steps)),
        Stage::Cycles => ("every cycle", "taps u:c_ycles w".into(), vec![1 << a.width], format!("each of the {} states' smallest state on its cycle", 1u64 << a.width)),
        Stage::Table => ("CRC-32's table", "crcTable".into(), vec![256], "each byte value stepped 8 times with the taps 0xEDB88320".into()),
        Stage::Crc => ("the checksum", "u:c_rc text".into(), vec![], "CRC-32 of the text's bytes".into()),
    };
    chip(name, &src, &dims, &meaning, m.focus == s, act(m, move || Action::Focus(s)))
}

fn controls(m: &UseReducerHandle<Model>) -> Html {
    let a = &m.ask;
    let d = m.dispatcher();
    let width = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        d.dispatch(Action::Width(v.parse().unwrap_or(8)));
    });
    let d = m.dispatcher();
    let steps = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        d.dispatch(Action::Steps(v.parse().unwrap_or(64)));
    });
    let d = m.dispatcher();
    let seed = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value();
        if let Ok(s) = v.trim().parse() {
            d.dispatch(Action::Seed(s));
        }
    });
    html! {
        <div class="controls">
            <select onchange={width} aria-label="width">
                { for WIDTHS.map(|w| html! { <option value={w.to_string()} selected={a.width == w}>{format!("{w} bits")}</option> }) }
            </select>
            <label>{"seed "}<input class="num" type="number" min="0" max={((1u64 << a.width) - 1).to_string()} value={a.seed.to_string()} onchange={seed} aria-label="seed" /></label>
            <select onchange={steps} aria-label="steps">
                { for STEPS.iter().map(|&k| html! { <option value={k.to_string()} selected={a.steps == k}>{format!("{k} steps")}</option> }) }
            </select>
            <span class="gen">{format!("X_eTaL ran in {:.0} ms", m.ms)}</span>
        </div>
    }
}

fn taps(m: &UseReducerHandle<Model>) -> Html {
    let a = &m.ask;
    let w = a.width;
    let best = a.taps == maximal(w);
    html! {
        <div class="taps">
            <span class="label">{"taps "}</span>
            { for (0..w).rev().map(|i| {
                let on = a.taps >> i & 1 == 1;
                let title = if i + 1 == w { "the top bit is always a tap (it is where the feedback enters)".to_string() } else { format!("bit {i}: click to flip") };
                html! { <button class={classes!("bit", on.then_some("on"))} disabled={i + 1 == w} {title} onclick={act(m, move || Action::Tap(i))}>{ if on { "1" } else { "0" } }</button> }
            }) }
            <span class="gen">{format!("taps = {} ({})", hex(a.taps, w), a.taps)}</span>
            if best { <span class="gen">{"maximal"}</span> } else { <button onclick={act(m, || Action::Maximal)}>{format!("Maximal taps for {w} bits")}</button> }
        </div>
    }
}

fn summary(r: &Run, w: usize, seed: u64) -> Html {
    let full = (1u64 << w) - 1;
    let period = if r.period == full && seed != 0 {
        format!("From seed {seed} the register is back after {} steps: period {} = 2^{w} - 1, every nonzero state once.", r.period, r.period)
    } else if seed == 0 {
        "Seed 0 never changes: the zero state is a cycle of its own, which is why the seed must not be 0.".to_string()
    } else {
        format!("From seed {seed} the register is back after {} steps: period {}, short of 2^{w} - 1 = {full}. These taps are not maximal.", r.period, r.period)
    };
    let g = grouped(&r.cycles);
    let parts: Vec<String> = g.iter().take(8).map(|&(len, n)| format!("{n} of length {len}")).collect();
    let more = if g.len() > 8 { ", ..." } else { "" };
    html! { <>
        <p><strong>{period}</strong></p>
        <p>{format!("All {} states at once: {} cycle{}, {}{more}.", 1u64 << w, r.cycles.len(), if r.cycles.len() == 1 { "" } else { "s" }, parts.join(", "))}</p>
    </> }
}

fn picture(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let a = &m.ask;
    let d = model.dispatcher();
    let onclick = Some(Callback::from(move |(_, t)| d.dispatch(Action::Pick(t))));
    let body = match &m.run {
        Ok(r) => {
            let stream: Vec<String> = r.out.chunks(8).map(|c| c.iter().map(u8::to_string).collect()).collect();
            html! { <>
                <Canvas rows={a.width} cols={a.steps} rgba={Rc::new(colors(&r.bits, a.width, a.steps, a.taps, a.pick))} {onclick} class="pic clickable strip" />
                <p class="note">{"The output, each state's lowest bit (the bottom row), in bytes:"}</p>
                <pre class="stream">{stream.join(" ")}</pre>
                { summary(r, a.width, a.seed) }
            </> }
        }
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    let note = "A row per bit, the highest at the top, a column per step from the seed on the left. Each step every bit moves down one row and the bottom bit falls out as the output; when it was 1, the tap rows (violet) flip. Click a column to see that step bit by bit.";
    panel("The register over time:", "h := taps u:r_un (steps, seed)", note, m.focus == Stage::History, body)
}

fn bit_row(label: Html, bits: &[u8], taps: u64, w: usize) -> Html {
    html! {
        <tr>
            <th>{label}</th>
            { for bits.iter().enumerate().map(|(j, &b)| {
                let tap = taps >> (w - 1 - j) & 1 == 1;
                html! { <td class={classes!((b == 1).then_some("one"), tap.then_some("tap"))}>{b}</td> }
            }) }
        </tr>
    }
}

fn inspector(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let a = &m.ask;
    let w = a.width;
    let body = match &m.run {
        Ok(r) => {
            let s = r.states[a.pick];
            let low = s & 1;
            html! {
                <div>
                    <p>{format!("Step {}: state {s} ({}), lowest bit {low}.", a.pick, hex(s, w))}</p>
                    <table class="bits">
                        <tr><th></th>{ for (0..w).rev().map(|i| html! { <th>{i}</th> }) }</tr>
                        { bit_row(code("s"), &r.step[0], a.taps, w) }
                        { bit_row(code("1 s_hiftRight s"), &r.step[1], a.taps, w) }
                        { bit_row(code("taps * 1 b_itAnd s"), &r.step[2], a.taps, w) }
                        { bit_row(code("taps u:s_tep s"), &r.step[3], a.taps, w) }
                    </table>
                    <p class="note">{"The rows are X_eTaL's "}{code("w u:b_its")}{" of each. "}{code("s_hiftRight")}{" moves every bit down one place, dropping the lowest; "}
                        {if low == 1 { "the lowest bit was 1, so the taps are XORed in: " } else { "the lowest bit was 0, so nothing is XORed in: " }}
                        {code("b_itXor")}{" flips exactly the tap columns where it has a 1. No carries: each column on its own."}</p>
                </div>
            }
        }
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    panel("One step, bit by bit:", "u:s_tep := { taps s -> (1 s_hiftRight s) b_itXor taps * 1 b_itAnd s }", "", m.focus == Stage::Step, body)
}

fn crc(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let d = model.dispatcher();
    let oninput = Callback::from(move |e: InputEvent| {
        let v = e.target_unchecked_into::<HtmlInputElement>().value();
        d.dispatch(Action::Text(v));
    });
    let body = match &m.run {
        Ok(r) => html! {
            <div>
                <div class="formula">
                    { code("text :=") }
                    <input type="text" value={m.ask.text.clone()} {oninput} aria-label="text" spellcheck="false" />
                </div>
                <p><strong>{format!("CRC-32 = {} ({})", r.crc_hex, r.crc)}</strong></p>
                <p class="note">{"The check value: CRC-32 of 123456789 is CBF43926. The first 8 entries of "}{code("crcTable")}{":"}</p>
                <pre class="stream">{r.table.join(" ")}</pre>
                <p class="note">{"Each entry is a byte value stepped 8 times by "}{code("u:s_tep")}{", the register above, with the 32-bit taps 0xEDB88320 (3988292384): all 256 at once, since "}
                    {code("u:s_tep")}{" works item by item. CRC-32 is that register fed the text a byte at a time; the table does a byte's 8 steps in one lookup."}</p>
            </div>
        },
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    panel("CRC-32 of a text:", "u:c_rc text", "", matches!(m.focus, Stage::Table | Stage::Crc), body)
}

#[function_component(App)]
pub fn app() -> Html {
    let model = use_reducer(Model::new);
    html! {
        <>
        <header>
            { header("Shift registers", "A linear feedback shift register: shift right, and when the bit that falls out is 1, flip the tap bits (b_itXor). With the right taps a w-bit register runs through all 2^w - 1 nonzero states before it repeats; every state's cycle is found at once, and the same step with 32 taps is CRC-32.", about(include_str!("../../demo.toml"))) }
            <nav class="timeline">{ for STAGES.iter().map(|&s| stage_chip(&model, s)) }</nav>
            { controls(&model) }
            { taps(&model) }
            { notice(&model.notice) }
        </header>
        <main>
            <div class="layout even">
                <div class="col">
                    { picture(&model) }
                    { crc(&model) }
                </div>
                <div class="col">
                    { inspector(&model) }
                    <section class="panel code">
                        <h2>{"The program"}</h2>
                        <p class="note">{"Exactly the program X_eTaL ran in your browser: the register, the steps, the picked step and the text (written in by the page), the core of lfsr.xtl, and the lines that print what the page shows. The stage you pick is highlighted."}</p>
                        { source(&model.program, model.focus) }
                    </section>
                </div>
            </div>
        </main>
        { footer() }
        </>
    }
}
