//! The page: a file's byte map and entropy strip, its histogram, one
//! byte inspected bit by bit, the BMP X_eTaL wrote, and the program it
//! ran.

use std::rc::Rc;

use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use microscope::canvas::Canvas;
use microscope::chrome::{about, chip, footer, header, notice, panel};
use microscope::source::code;

use crate::micro::{class_of, data_url, file_name, histogram_rgba, map_rgba, rows_of, Picture, CLASSES, COLS, GAP, MAX_BYTES, OUT, PALETTE, SAMPLES, STRIP};
use crate::model::{Action, Model};
use crate::view::{source, Stage, STAGES};

fn act(m: &UseReducerHandle<Model>, a: impl Fn() -> Action + 'static) -> Callback<MouseEvent> {
    let d = m.dispatcher();
    Callback::from(move |_| d.dispatch(a()))
}

fn stage_chip(m: &UseReducerHandle<Model>, s: Stage) -> Html {
    let n = m.ask.bytes.len();
    let image = m.picture.as_ref().map_or(0, |p| p.image.len());
    let (name, src, dims, meaning): (&str, &str, Vec<usize>, String) = match s {
        Stage::Bytes => ("the bytes", "b := []B_GET path", vec![n], format!("the file's {n} bytes, a Byte vector")),
        Stage::Classes => ("the classes", "c", vec![n], "each byte's class, 1 to 4".into()),
        Stage::Histogram => ("the histogram", "h", vec![256], "how many bytes have each value".into()),
        Stage::Entropy => ("the entropy", "e", vec![n / COLS], "bits a byte in each full 64-byte row".into()),
        Stage::Bits => ("one byte's bits", "8 u:b_its x", vec![1, 8], "the picked byte's bits, highest first".into()),
        Stage::Image => ("the image", "header c_at pixels", vec![image], "the BMP file []B_PUT wrote".into()),
    };
    chip(name, src, &dims, &meaning, m.focus == s, act(m, move || Action::Focus(s)))
}

fn controls(m: &UseReducerHandle<Model>) -> Html {
    let d = m.dispatcher();
    let sample = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        if let Ok(i) = v.parse() {
            d.dispatch(Action::Sample(i));
        }
    });
    let d = m.dispatcher();
    let file = Callback::from(move |e: Event| {
        let input = e.target_unchecked_into::<HtmlInputElement>();
        let Some(f) = input.files().and_then(|l| l.get(0)) else { return };
        let d = d.clone();
        if f.size() > MAX_BYTES as f64 {
            d.dispatch(Action::Notice(format!("{} has {} bytes; the page reads at most {MAX_BYTES} (16 KB)", f.name(), f.size())));
            return;
        }
        spawn_local(async move {
            match JsFuture::from(f.array_buffer()).await {
                Ok(buf) => d.dispatch(Action::File(f.name(), js_sys::Uint8Array::new(&buf).to_vec())),
                Err(_) => d.dispatch(Action::Notice(format!("could not read {}", f.name()))),
            }
        });
    });
    let can_reread = m.picture.as_ref().is_ok_and(|p| p.image.len() <= MAX_BYTES);
    html! {
        <div class="controls">
            <select onchange={sample} aria-label="sample file">
                { for SAMPLES.iter().enumerate().map(|(i, s)| html! {
                    <option value={i.to_string()} selected={m.sample == Some(i)}>{s.label}</option> }) }
                if m.sample.is_none() { <option value="" selected=true>{format!("{}: your own file", file_name(&m.ask.name))}</option> }
            </select>
            <label class="file">{"Your own file (up to 16 KB): "}<input type="file" onchange={file} aria-label="your own file" /></label>
            if can_reread { <button onclick={act(m, || Action::Image)}>{"Read the image it wrote"}</button> }
            <span class="gen">{format!("{} bytes, {} rows; X_eTaL ran in {:.0} ms", m.ask.bytes.len(), rows_of(m.ask.bytes.len()), m.ms)}</span>
        </div>
    }
}

fn legend(p: &Picture) -> Html {
    let counts: Vec<usize> = (1..=4).map(|k| p.classes.iter().filter(|&&c| c == k).count()).collect();
    html! {
        <ul class="legend">
            { for (1..=4).map(|k| {
                let [r, g, b] = PALETTE[k];
                html! { <li><span class="swatch" style={format!("background: rgb({r}, {g}, {b})")}></span>{format!("{}: {}", CLASSES[k], counts[k - 1])}</li> }
            }) }
        </ul>
    }
}

fn map(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let d = model.dispatcher();
    let n = m.ask.bytes.len();
    let onclick = Some(Callback::from(move |(r, c): (usize, usize)| {
        if c < COLS && r * COLS + c < n {
            d.dispatch(Action::Pick(r * COLS + c));
        }
    }));
    let rows = rows_of(n);
    let o = m.ask.offset;
    let body = match &m.picture {
        Ok(p) => html! { <>
            <Canvas rows={rows} cols={COLS + GAP + STRIP} rgba={Rc::new(map_rgba(p))} mark={Some((o / COLS, o % COLS))} {onclick} class="map" />
            { legend(p) }
        </> },
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    let note = "One pixel a byte, 64 to a row, colored by its class (c); the strip at the right is each full row's entropy (e), dark for 0 bits a byte to bright for 6, the most 64 bytes can hold. Click a byte to inspect it.";
    let focus = matches!(m.focus, Stage::Bytes | Stage::Classes | Stage::Entropy);
    panel(&format!("{}, byte by byte:", file_name(&m.ask.name)), "c", note, focus, body)
}

fn bit_row(label: &str, bits: &[u8]) -> Html {
    html! {
        <tr>
            <th>{label}</th>
            { for bits.iter().map(|&b| html! { <td class={if b == 1 { "one" } else { "" }}>{b}</td> }) }
        </tr>
    }
}

fn inspector(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let o = m.ask.offset;
    let body = match &m.picture {
        Ok(p) => {
            let b = &p.byte;
            let class = p.classes[o] as usize;
            let printable = if (32..127).contains(&b.value) { format!(", the character '{}'", b.value as char) } else { String::new() };
            html! {
                <div>
                    <p>{format!("Byte at offset {o} (0x{o:04x}): 0x{:02x}, {}{printable}; class {class}, {}.", b.value, b.value, CLASSES[class])}</p>
                    <table class="bits">
                        <tr><th></th>{ for (0..8).rev().map(|i| html! { <th>{format!("{}", 1u32 << i)}</th> }) }</tr>
                        { bit_row(&format!("0x{:02x}", b.value), &b.bits) }
                    </table>
                    <p>{format!("High nibble {} (0x{:x}), low nibble {} (0x{:x}); {} bytes of the file have this value.", b.high, b.high, b.low, b.low, p.histogram[b.value as usize])}</p>
                    <p class="note">{"The nibbles are "}{code("4 s_hiftRight x")}{" and "}{code("(b_yte 15) b_itAnd x")}{", the bits "}{code("8 u:b_its x")}{", all on the Byte itself, never an Int. The class is the high bit ("}{code("7 s_hiftRight b")}{") and two Byte comparisons."}</p>
                </div>
            }
        }
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    panel("One byte, bit by bit:", "8 u:b_its x", "", m.focus == Stage::Bits, body)
}

fn histogram(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let d = model.dispatcher();
    let bytes = m.ask.bytes.clone();
    let onclick = Some(Callback::from(move |(r, c): (usize, usize)| {
        let v = (16 * r + c) as u8;
        if let Some(o) = bytes.iter().position(|&b| b == v) {
            d.dispatch(Action::Pick(o));
        }
    }));
    let body = match &m.picture {
        Ok(p) => {
            let v = p.byte.value as usize;
            let top: Vec<usize> = {
                let mut idx: Vec<usize> = (0..256).collect();
                idx.sort_by_key(|&i| std::cmp::Reverse(p.histogram[i]));
                idx.into_iter().take(4).filter(|&i| p.histogram[i] > 0).collect()
            };
            html! { <>
                <Canvas rows={16} cols={16} rgba={Rc::new(histogram_rgba(&p.histogram))} mark={Some((v / 16, v % 16))} {onclick} class="hist" />
                <p class="note">{"Most common: "}{ top.iter().map(|&i| format!("0x{i:02x} ({}, {})", p.histogram[i], CLASSES[class_of(i as u8) as usize])).collect::<Vec<_>>().join("; ") }</p>
            </> }
        }
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    let note = "How many bytes have each value, on a log scale: the high nibble down, the low nibble across, so text fills rows 2 to 7 and zeros the top-left corner. Click a value to inspect its first byte.";
    panel("The histogram, 16 by 16:", "h", note, m.focus == Stage::Histogram, body)
}

fn image(model: &UseReducerHandle<Model>) -> Html {
    let m: &Model = model;
    let body = match &m.picture {
        Ok(p) => html! {
            <div>
                <img class="bmp" src={data_url(&p.image)} alt="the BMP file X_eTaL wrote" />
                <p class="note">{format!("{OUT}, {} bytes: a 54-byte header, then {} rows of {} pixels, bottom row first, blue, green, red. X_eTaL wrote it with []B_PUT into the page's memory; your browser's own image decoder draws it.", p.image.len(), rows_of(m.ask.bytes.len()), COLS)}</p>
                <p class="note">{"First bytes: "}{ p.image.iter().take(26).map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ") }</p>
            </div>
        },
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    panel("The image X_eTaL wrote:", "(header c_at pixels) []B_PUT out", "", m.focus == Stage::Image, body)
}

#[function_component(App)]
pub fn app() -> Html {
    let model = use_reducer(Model::new);
    html! {
        <>
        <header>
            { header("Bytes as a picture", "A file's bytes, read by []B_GET as a Byte vector and drawn one pixel a byte by class: zeros, control characters, printable text and high bytes each look different, so a file's structure shows at a glance. The histogram and the entropy of each row say what the regions hold, and X_eTaL writes the picture as a real BMP file with []B_PUT.", about(include_str!("../../demo.toml"))) }
            <nav class="timeline">{ for STAGES.iter().map(|&s| stage_chip(&model, s)) }</nav>
            { controls(&model) }
            { notice(&model.notice) }
        </header>
        <main>
            <div class="layout even">
                <div class="col">{ map(&model) }{ image(&model) }</div>
                <div class="col">
                    { inspector(&model) }
                    { histogram(&model) }
                    <section class="panel code">
                        <h2>{"The program"}</h2>
                        <p class="note">{"Exactly the program X_eTaL ran in your browser: the file's name (the page puts its bytes in memory, where []B_GET reads them), the core of binvis.xtl, and the lines printing what the page draws. The stage you pick is highlighted."}</p>
                        { source(&model.program, model.focus) }
                    </section>
                </div>
            </div>
        </main>
        { footer() }
        </>
    }
}
