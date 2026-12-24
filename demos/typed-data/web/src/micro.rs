//! The model: the demo's own X_eTaL program (typed-data.xtl), whose
//! core is the schema (the type the table is read with) and the stages
//! of the pipeline. The browser has no files, so the page writes the
//! table's text into the program and reads it with `[]X_READ`, by the
//! same rules (and the same schema) as the command line's `[]X_GET`;
//! then it runs every stage and prints each result's columns.

use microscope::run::{numbers, output, section};

/// The command-line program; the page runs its core.
pub const SOURCE: &str = include_str!("../../typed-data.xtl");
/// The table the command line reads.
pub const DATA: &str = include_str!("../../planets.xtln");

const CORE_START: &str = "# -- the schema and the stages of the pipeline";
const CORE_END: &str = "# -- end of the core";

pub fn core() -> &'static str {
    section(SOURCE, CORE_START, CORE_END)
}

/// The value of an entry `body := ...` of a .xtln file: what follows
/// `body := ` (the data text the page edits).
pub fn value_of(file: &str) -> &str {
    file.find("body := ").map_or(file, |i| &file[i + "body := ".len()..]).trim_end()
}

/// A preset of the data text: the file as written, or one of the
/// deliberately wrong copies the command line also checks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub file: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "planets.xtln, as written", file: DATA },
    Preset { name: "Wrong: a Float radius (2439.7)", file: include_str!("../../wrong/radius-float.xtln") },
    Preset { name: "Wrong: a word for a number", file: include_str!("../../wrong/word.xtln") },
    Preset { name: "Wrong: years renamed period", file: include_str!("../../wrong/renamed.xtln") },
];

/// `text` as an X_eTaL raw string literal (ST4), so the program shows
/// the data exactly as written: `r"..."` when it holds no quote, else
/// `r#"..."#` with as many `#` as it takes that no `"` in the text is
/// followed by them (a raw string ends only there). Carriage returns
/// are dropped (the reader refuses them).
pub fn quoted(text: &str) -> String {
    let text = text.replace('\r', "");
    let h = (0..).map(|n| "#".repeat(n)).find(|h| !text.contains(&format!("\"{h}"))).unwrap_or_default();
    format!("r{h}\"{text}\"{h}")
}

/// The columns of a table: (field name, is it text).
pub const BODY: [(&str, bool); 5] = [("name", true), ("kind", true), ("au", false), ("years", false), ("radiusKm", false)];
pub const WITH_RATIO: [(&str, bool); 6] =
    [("name", true), ("kind", true), ("au", false), ("years", false), ("radiusKm", false), ("ratio", false)];
pub const GROUPS: [(&str, bool); 3] = [("kind", true), ("count", false), ("ratio", false)];

/// The statements printing every column of the table `value` (one line
/// each): a text column as its rows' text side by side (`m_ix`, each
/// padded to the longest), a number column as its numbers.
fn show(value: &str, cols: &[(&str, bool)]) -> String {
    let mut s = String::new();
    for (i, &(_, text)) in cols.iter().enumerate() {
        let parts: Vec<&str> = (0..cols.len()).map(|j| if i == j { "(_, c)" } else { "_" }).collect();
        let print = if text { "r_avel m_ix c" } else { "r_avel c" };
        s.push_str(&format!("({{ ({}) -> {print} }})_ {value}\n", parts.join(", ")));
    }
    s
}

/// The program for the data text, exactly as run: the text, the core,
/// the table read with schema's type, each stage of the pipeline, the
/// chart (the command line's pipeline, `t_hen` in pipeline order) and
/// the groups, then every result's columns, a line each.
pub fn program(text: &str) -> String {
    let mut p = format!("text := {}\n{}", quoted(text), core());
    p.push_str("body := text []X_READ schema\n");
    p.push_str("ratio := u:w_ithRatio body\nsorted := u:b_yDistance ratio\nplanets := u:p_lanets sorted\n");
    p.push_str("chart := 'u:p_ipeline 'u:c_hart t_hen body\ngroups := 'u:p_repared 'u:g_roups t_hen body\n");
    p.push_str("# what the page shows: every column of every stage, a line each\n");
    p.push_str(&show("body", &BODY));
    p.push_str("({ (_, _, _, _, _, (_, q)) -> q })_ ratio\n");
    p.push_str(&show("sorted", &WITH_RATIO));
    p.push_str(&show("planets", &WITH_RATIO));
    p.push_str("s_hape chart\nr_avel chart\n");
    p.push_str(&show("groups", &GROUPS));
    p
}

/// A column as X_eTaL gave it back.
#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    Text(Vec<String>),
    Numbers(Vec<f64>),
}

impl Column {
    pub fn len(&self) -> usize {
        match self {
            Column::Text(v) => v.len(),
            Column::Numbers(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn text(&self) -> &[String] {
        match self {
            Column::Text(v) => v,
            Column::Numbers(_) => &[],
        }
    }

    pub fn numbers(&self) -> &[f64] {
        match self {
            Column::Numbers(v) => v,
            Column::Text(_) => &[],
        }
    }
}

/// A table: named columns of one length.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub names: Vec<&'static str>,
    pub columns: Vec<Column>,
}

impl Table {
    pub fn rows(&self) -> usize {
        self.columns.iter().find(|c| matches!(c, Column::Numbers(_))).map_or(0, Column::len)
    }

    pub fn column(&self, name: &str) -> &Column {
        let i = self.names.iter().position(|n| *n == name).expect("a column of the table");
        &self.columns[i]
    }
}

/// What X_eTaL gave: the table read, the ratio derived, the rows
/// sorted, the planets kept, the chart's rows and the groups.
#[derive(Clone, Debug, PartialEq)]
pub struct Result {
    pub body: Table,
    pub ratio: Vec<f64>,
    pub sorted: Table,
    pub planets: Table,
    pub chart: Vec<String>,
    pub groups: Table,
}

/// A text column printed as `r_avel m_ix`: `rows` texts of one width.
fn texts(line: &str, rows: usize) -> std::result::Result<Vec<String>, String> {
    let chars: Vec<char> = line.chars().collect();
    if rows == 0 {
        return Ok(vec![]);
    }
    if !chars.len().is_multiple_of(rows) {
        return Err(format!("unexpected text column: {} characters for {rows} rows", chars.len()));
    }
    Ok(chars.chunks(chars.len() / rows).map(|c| c.iter().collect::<String>().trim_end().to_string()).collect())
}

/// Read a table's columns from the next lines of `out`.
fn table(out: &mut std::slice::Iter<String>, cols: &[(&'static str, bool)]) -> std::result::Result<Table, String> {
    let lines: Vec<&String> = cols.iter().filter_map(|_| out.next()).collect();
    let rows = cols.iter().zip(&lines).find(|((_, t), _)| !t).map_or(0, |(_, l)| l.split_whitespace().count());
    let mut columns = vec![];
    for ((_, text), line) in cols.iter().zip(lines) {
        columns.push(match text {
            true => Column::Text(texts(line, rows)?),
            false => Column::Numbers(numbers(line, rows)?),
        });
    }
    Ok(Table { names: cols.iter().map(|c| c.0).collect(), columns })
}

/// The number of lines the program prints.
pub const LINES: usize = BODY.len() + 1 + 2 * WITH_RATIO.len() + 2 + GROUPS.len();

/// Run the pipeline on the data text; an X_eTaL error (the text does not
/// read, or does not have the schema's type) is the Err.
pub fn run(text: &str) -> std::result::Result<Result, String> {
    let out = output(&program(text), LINES)?;
    let mut it = out.iter();
    let body = table(&mut it, &BODY)?;
    let ratio = numbers(it.next().map_or("", String::as_str), body.rows())?;
    let sorted = table(&mut it, &WITH_RATIO)?;
    let planets = table(&mut it, &WITH_RATIO)?;
    let shape: Vec<usize> = numbers(it.next().map_or("", String::as_str), 2)?;
    let chart = texts(it.next().map_or("", String::as_str), shape[0])?;
    let groups = table(&mut it, &GROUPS)?;
    Ok(Result { body, ratio, sorted, planets, chart, groups })
}
