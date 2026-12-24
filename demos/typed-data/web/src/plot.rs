//! The log-log plot of distance against period: every body on Kepler's
//! line, P = a^(3/2), a straight line of slope 3/2 on log axes.

use yew::prelude::*;

use crate::micro::Table;

const W: f64 = 420.0;
const H: f64 = 320.0;
const PAD: f64 = 44.0;

/// The decades from below the smallest to above the largest of `v`.
pub fn decades(v: &[f64]) -> (i32, i32) {
    let pos: Vec<f64> = v.iter().copied().filter(|x| *x > 0.0 && x.is_finite()).collect();
    let lo = pos.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = pos.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if pos.is_empty() {
        return (-1, 1);
    }
    let (a, b) = (lo.log10().floor() as i32, hi.log10().ceil() as i32);
    (a, if b > a { b } else { a + 1 })
}

struct Axes {
    x: (i32, i32),
    y: (i32, i32),
}

impl Axes {
    fn px(&self, a: f64) -> f64 {
        PAD + (a.log10() - self.x.0 as f64) / (self.x.1 - self.x.0) as f64 * (W - 2.0 * PAD)
    }
    fn py(&self, p: f64) -> f64 {
        H - PAD - (p.log10() - self.y.0 as f64) / (self.y.1 - self.y.0) as f64 * (H - 2.0 * PAD)
    }
}

fn grid(ax: &Axes) -> Html {
    let xs = (ax.x.0..=ax.x.1).map(|d| {
        let x = ax.px(10f64.powi(d));
        html! { <g>
            <line class="grid" x1={x.to_string()} y1={PAD.to_string()} x2={x.to_string()} y2={(H - PAD).to_string()} />
            <text class="tick" x={x.to_string()} y={(H - PAD + 16.0).to_string()} text-anchor="middle">{label(d)}</text>
        </g> }
    });
    let ys = (ax.y.0..=ax.y.1).map(|d| {
        let y = ax.py(10f64.powi(d));
        html! { <g>
            <line class="grid" x1={PAD.to_string()} y1={y.to_string()} x2={(W - PAD).to_string()} y2={y.to_string()} />
            <text class="tick" x={(PAD - 6.0).to_string()} y={(y + 4.0).to_string()} text-anchor="end">{label(d)}</text>
        </g> }
    });
    html! { <>{ for xs }{ for ys }</> }
}

fn label(d: i32) -> String {
    match d {
        d if d >= 0 => format!("{}", 10u64.pow(d as u32)),
        d => format!("{}", 10f64.powi(d)),
    }
}

/// The plot of a table with the columns name, kind, au and years: a dot
/// per body (hollow for a dwarf planet), and Kepler's line.
pub fn plot(t: &Table) -> Html {
    let (names, kinds) = (t.column("name").text(), t.column("kind").text());
    let (a, p) = (t.column("au").numbers(), t.column("years").numbers());
    let ax = Axes { x: decades(a), y: decades(p) };
    // Kepler's line across the plot: P = a^1.5, clipped to the axes.
    let (a0, a1) = (10f64.powi(ax.x.0), 10f64.powi(ax.x.1));
    let line = html! { <line class="kepler" x1={ax.px(a0).to_string()} y1={ax.py(a0.powf(1.5)).to_string()}
        x2={ax.px(a1).to_string()} y2={ax.py(a1.powf(1.5)).to_string()} /> };
    let dots = (0..a.len()).filter(|&i| a[i] > 0.0 && p[i] > 0.0).map(|i| {
        let (x, y) = (ax.px(a[i]), ax.py(p[i]));
        let kind = kinds.get(i).cloned().unwrap_or_default();
        let name = names.get(i).cloned().unwrap_or_default();
        html! { <g class={classes!("body", kind.clone())}>
            <title>{format!("{name}: {} AU, {} years ({kind})", a[i], p[i])}</title>
            <circle cx={x.to_string()} cy={y.to_string()} r="5" />
            <text x={(x + 8.0).to_string()} y={(y + 4.0).to_string()}>{name}</text>
        </g> }
    });
    html! {
        <svg class="kepler-plot" viewBox={format!("0 0 {W} {H}")} role="img" aria-label="orbital period against distance from the Sun, on log scales">
            <defs><clipPath id="inside"><rect x={PAD.to_string()} y={PAD.to_string()} width={(W - 2.0 * PAD).to_string()} height={(H - 2.0 * PAD).to_string()} /></clipPath></defs>
            { grid(&ax) }
            <g clip-path="url(#inside)">{ line }</g>
            { for dots }
            <text class="axis" x={(W / 2.0).to_string()} y={(H - 6.0).to_string()} text-anchor="middle">{"distance from the Sun, a (AU)"}</text>
            <text class="axis" x="12" y={(H / 2.0).to_string()} text-anchor="middle" transform={format!("rotate(-90 12 {})", H / 2.0)}>{"period, P (years)"}</text>
        </svg>
    }
}
