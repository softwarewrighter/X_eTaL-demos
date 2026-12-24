//! The page: the data text (editable), the table at the stage in
//! focus, the plot of distance against period, X_eTaL's bar chart and
//! groups, and the program X_eTaL ran.

use web_sys::{HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use microscope::chrome::{about, chip, footer, header, notice, panel};
use microscope::source::code;

use crate::micro::{Column, Result, Table, PRESETS};
use crate::model::{Action, Model};
use crate::plot::plot;
use crate::view::{source, Stage, STAGES};

fn act(m: &UseReducerHandle<Model>, a: impl Fn() -> Action + 'static) -> Callback<MouseEvent> {
    let d = m.dispatcher();
    Callback::from(move |_| d.dispatch(a()))
}

/// Each column's type, as the schema gives it (and the derived ones).
fn type_of(name: &str) -> &'static str {
    match name {
        "name" | "kind" => "Box Char",
        "radiusKm" | "count" => "Int",
        _ => "Float",
    }
}

/// What a stage shows: its name, code, shape, meaning and table.
fn stage_info(r: &Result, s: Stage) -> (&'static str, &'static str, Vec<usize>, &'static str) {
    match s {
        Stage::Read => ("read", "text []X_READ schema", vec![r.body.rows(), 5], "the table, with schema's type: a row per body"),
        Stage::Ratio => ("derive", "u:w_ithRatio body", vec![r.body.rows(), 6], "a sixth column, P^2 / a^3"),
        Stage::Sort => ("sort", "u:b_yDistance ratio", vec![r.sorted.rows(), 6], "the rows by distance from the Sun"),
        Stage::Keep => ("filter", "u:p_lanets sorted", vec![r.planets.rows(), 6], "the rows that are not dwarf planets"),
        Stage::Chart => ("chart", "'u:p_ipeline 'u:c_hart t_hen body", vec![r.chart.len(), r.chart.first().map_or(0, |l| l.chars().count())], "the periods as bars, a log scale"),
        Stage::Groups => ("group", "'u:p_repared 'u:g_roups t_hen body", vec![r.groups.rows(), 3], "a row per kind: count, mean ratio"),
    }
}

fn stage_chip(m: &UseReducerHandle<Model>, r: &Result, s: Stage) -> Html {
    let (name, src, dims, meaning) = stage_info(r, s);
    chip(name, src, &dims, meaning, m.focus == s, act(m, move || Action::Focus(s)))
}

fn cell(c: &Column, i: usize, name: &str) -> Html {
    match c {
        Column::Text(v) => html! { <td class="text">{v.get(i).cloned().unwrap_or_default()}</td> },
        Column::Numbers(v) => {
            let x = v.get(i).copied().unwrap_or(f64::NAN);
            let shown = match name {
                "ratio" => format!("{x:.4}"),
                "radiusKm" | "count" => format!("{x}"),
                _ => format!("{x:?}"),
            };
            html! { <td title={format!("{x:?}")}>{shown}</td> }
        }
    }
}

fn table(t: &Table, extra: Option<(&str, &[f64])>) -> Html {
    let mut names: Vec<&str> = t.names.clone();
    let mut columns: Vec<Column> = t.columns.clone();
    if let Some((n, v)) = extra {
        names.push(n);
        columns.push(Column::Numbers(v.to_vec()));
    }
    html! {
        <table class="data">
            <tr>{ for names.iter().map(|n| html! { <th>{*n}<br /><span class="ty">{type_of(n)}</span></th> }) }</tr>
            { for (0..t.rows()).map(|i| html! {
                <tr>{ for columns.iter().zip(&names).map(|(c, n)| cell(c, i, n)) }</tr> }) }
        </table>
    }
}

fn table_panel(m: &Model, r: &Result) -> Html {
    let (title, body, note) = match m.focus {
        Stage::Read => ("The table read:", table(&r.body, None), "The data text read by []X_READ with the schema's type: these columns, with these element types, or nothing."),
        Stage::Ratio => ("Kepler's ratio derived:", table(&r.body, Some(("ratio", &r.ratio))), "P^2 / a^3, with P in years and a in AU: 1 for Earth by the choice of units, and about 1 for every other body."),
        Stage::Sort => ("Sorted by distance:", table(&r.sorted, None), "Every column reordered by g_rade of the distances."),
        Stage::Keep | Stage::Chart => ("The planets kept:", table(&r.planets, None), "The rows whose kind is not dwarf: w_here of a mask, then every column selected."),
        Stage::Groups => ("By kind:", table(&r.groups, None), "One row per kind (u_nique): how many bodies, and their mean ratio."),
    };
    let src = stage_info(r, m.focus).1;
    panel(title, src, note, true, body)
}

fn data_panel(m: &UseReducerHandle<Model>) -> Html {
    let d = m.dispatcher();
    let onchange = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlTextAreaElement>().value();
        d.dispatch(Action::Text(v));
    });
    let d = m.dispatcher();
    let preset = Callback::from(move |e: Event| {
        let v = e.target_unchecked_into::<HtmlSelectElement>().value();
        if let Ok(i) = v.parse() {
            d.dispatch(Action::Preset(i));
        }
    });
    let body = html! { <>
        <select onchange={preset} aria-label="data">
            { for PRESETS.iter().enumerate().map(|(i, p)| html! {
                <option value={i.to_string()} selected={m.preset == Some(i)}>{p.name}</option> }) }
            if m.preset.is_none() { <option value="" selected=true>{"Your own data"}</option> }
        </select>
        <textarea class="data" rows="9" spellcheck="false" aria-label="the data text" value={m.text.clone()} {onchange} />
        { for m.refused.iter().map(|e| html! { <pre class="refused">{e}</pre> }) }
    </> };
    let note = "The value of the entry body in planets.xtln. Edit it and click outside: change a number, add a body, or break a type (a word where a number goes, 2439.7 for an Int radius, a field renamed) to see X_eTaL refuse it.";
    panel("The data:", "body := ...", note, m.focus == Stage::Read, body)
}

fn summary(m: &Model, r: &Result) -> Html {
    let q = r.ratio.iter().copied();
    let lo = q.clone().fold(f64::INFINITY, f64::min);
    let hi = q.fold(f64::NEG_INFINITY, f64::max);
    html! {
        <div class="controls">
            <span>{format!("{} bodies read, {} planets kept; Kepler's ratio from {lo:.4} to {hi:.4}", r.body.rows(), r.planets.rows())}</span>
            <span class="gen">{format!("X_eTaL ran in {:.0} ms", m.ms)}</span>
        </div>
    }
}

fn pictures(m: &Model, r: &Result) -> Html {
    let note = "Each body at its distance a and period P, both on log scales; the line is P = a^(3/2), Kepler's third law: on log axes a straight line of slope 3/2. Hollow dots are dwarf planets.";
    let chart = html! { <pre class="chart">{ r.chart.join("\n") }</pre> };
    html! { <>
        { panel("Kepler's third law:", "u:p_repared body", note, m.focus == Stage::Ratio || m.focus == Stage::Sort, plot(&r.sorted)) }
        { panel("X_eTaL's bar chart:", "'u:p_ipeline 'u:c_hart t_hen body", "The command line's pipeline, in pipeline order: derive, sort, keep the planets, chart. Ten characters a decade of period, from 0.1 year.", m.focus == Stage::Chart, chart) }
    </> }
}

#[function_component(App)]
pub fn app() -> Html {
    let model = use_reducer(Model::new);
    let lede = "A table in X_eTaL's own notation for data, read with the type the program gives: field names, element types and ranks are checked, so a word where a number goes, a Float where an Int goes or a renamed field is an error, never a wrong answer. Then a pipeline in pipeline order (t_hen) derives Kepler's ratio P^2 / a^3, which is about 1 for every body.";
    let main = match &model.result {
        Ok(r) => html! { <>
            <nav class="timeline">{ for STAGES.iter().map(|&s| stage_chip(&model, r, s)) }</nav>
            { summary(&model, r) }
            { notice(&model.notice) }
            <div class="layout even">
                <div class="col">
                    { data_panel(&model) }
                    { table_panel(&model, r) }
                </div>
                <div class="col">
                    { pictures(&model, r) }
                    <section class="panel code">
                        <h2>{"The program"}</h2>
                        <p class="note">{"Exactly the program X_eTaL ran in your browser: the data text (written in by the page as a raw string, exactly as in planets.xtln), the core of typed-data.xtl, "}{code("body := text []X_READ schema")}{", each stage, and the lines printing what the page shows. The stage you pick is highlighted."}</p>
                        { source(&model.program, model.focus) }
                    </section>
                </div>
            </div>
        </> },
        Err(e) => html! { <pre class="error">{e}</pre> },
    };
    html! {
        <>
        <header>
            { header("Typed data", lede, about(include_str!("../../demo.toml"))) }
        </header>
        <main>{ main }</main>
        { footer() }
        </>
    }
}
