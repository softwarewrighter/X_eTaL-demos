use typed_data_web::micro::{core, program, quoted, run, value_of, Column, Table, DATA, PRESETS, SOURCE};

/// The table as Rust reads planets.xtln: (name, kind, au, years, radius).
fn rows() -> Vec<(String, String, f64, f64, f64)> {
    let col = |field: &str| -> Vec<String> {
        let line = DATA.lines().find(|l| l.trim_start().starts_with(&format!("(\"{field}\","))).unwrap();
        let body = line.split_once(',').unwrap().1.trim().trim_end_matches(',').trim_end_matches(')');
        body.split_whitespace().map(|w| w.trim_matches('"').to_string()).collect()
    };
    let (n, k, a, p, r) = (col("name"), col("kind"), col("au"), col("years"), col("radiusKm"));
    let f = |v: &str| v.parse::<f64>().unwrap();
    (0..n.len()).map(|i| (n[i].clone(), k[i].clone(), f(&a[i]), f(&p[i]), f(&r[i]))).collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * b.abs().max(1.0)
}

#[test]
fn the_page_runs_the_command_line_programs_core() {
    assert!(core().starts_with("# -- the schema and the stages of the pipeline"));
    assert!(core().contains("schema := ((\"name\", \"\" \"\"), (\"kind\", \"\" \"\"), (\"au\", 0.0 0.0), (\"years\", 0.0 0.0), (\"radiusKm\", 0 0))"));
    assert!(core().contains("u:p_ipeline := { t -> 'u:p_repared 'u:p_lanets t_hen t }"));
    assert!(SOURCE.contains(core()));
    assert!(SOURCE.contains("body := (\"planets.xtln\", \"body\") []X_GET schema"));
    assert!(SOURCE.contains("'u:p_ipeline 'u:c_hart t_hen body"));
    let p = program(value_of(DATA));
    assert!(p.contains(core()));
    assert!(p.contains("body := text []X_READ schema"));
}

#[test]
fn the_table_read_is_the_file() {
    let r = run(value_of(DATA)).unwrap();
    let want = rows();
    assert_eq!(r.body.rows(), 11);
    for (i, (n, k, a, p, rad)) in want.iter().enumerate() {
        assert_eq!(&r.body.column("name").text()[i], n);
        assert_eq!(&r.body.column("kind").text()[i], k);
        assert_eq!(r.body.column("au").numbers()[i], *a);
        assert_eq!(r.body.column("years").numbers()[i], *p);
        assert_eq!(r.body.column("radiusKm").numbers()[i], *rad);
    }
}

#[test]
fn keplers_ratio_is_about_one_for_every_body() {
    let r = run(value_of(DATA)).unwrap();
    for (i, (n, _, a, p, _)) in rows().iter().enumerate() {
        let q = p * p / (a * a * a);
        assert!(close(r.ratio[i], q), "{n}: {} against {q}", r.ratio[i]);
        assert!((q - 1.0).abs() < 0.002, "{n}: {q}");
    }
    let earth = rows().iter().position(|b| b.0 == "Earth").unwrap();
    assert_eq!(r.ratio[earth], 1.0, "1 AU and 1 year make Earth's exactly 1");
}

fn same(t: &Table, want: &[&(String, String, f64, f64, f64)]) {
    assert_eq!(t.rows(), want.len());
    for (i, b) in want.iter().enumerate() {
        assert_eq!(t.column("name").text()[i], b.0);
        assert_eq!(t.column("kind").text()[i], b.1);
        assert_eq!(t.column("au").numbers()[i], b.2);
        assert_eq!(t.column("years").numbers()[i], b.3);
        assert_eq!(t.column("radiusKm").numbers()[i], b.4);
        assert!(close(t.column("ratio").numbers()[i], b.3 * b.3 / (b.2 * b.2 * b.2)));
    }
}

#[test]
fn sorting_and_filtering_match_rust() {
    let r = run(value_of(DATA)).unwrap();
    let all = rows();
    let mut sorted: Vec<_> = all.iter().collect();
    sorted.sort_by(|x, y| x.2.partial_cmp(&y.2).unwrap());
    same(&r.sorted, &sorted);
    let planets: Vec<_> = sorted.iter().copied().filter(|b| b.1 != "dwarf").collect();
    same(&r.planets, &planets);
    let names: Vec<&str> = planets.iter().map(|b| b.0.as_str()).collect();
    assert_eq!(names, ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"]);
}

#[test]
fn the_chart_is_ten_characters_a_decade() {
    let r = run(value_of(DATA)).unwrap();
    assert_eq!(r.chart.len(), 8);
    for (row, (name, p)) in r.chart.iter().zip(r.planets.column("name").text().iter().zip(r.planets.column("years").numbers())) {
        assert!(row.starts_with(name.as_str()), "{row}");
        let bars = row.chars().filter(|&c| c == '#').count();
        assert_eq!(bars as f64, (10.0 * (1.0 + p.log10())).ceil().max(0.0), "{row}");
        assert!(row.trim_end().ends_with(&format!("{p:?}")), "{row}");
    }
}

#[test]
fn the_groups_count_and_average_each_kind() {
    let r = run(value_of(DATA)).unwrap();
    let kinds = r.groups.column("kind").text().to_vec();
    assert_eq!(kinds, ["rocky", "dwarf", "giant"], "in order of first appearance by distance");
    for (i, k) in kinds.iter().enumerate() {
        let of: Vec<f64> = rows().iter().filter(|b| &b.1 == k).map(|b| b.3 * b.3 / (b.2 * b.2 * b.2)).collect();
        assert_eq!(r.groups.column("count").numbers()[i], of.len() as f64);
        let mean = of.iter().sum::<f64>() / of.len() as f64;
        assert!(close(r.groups.column("ratio").numbers()[i], mean), "{k}");
    }
}

#[test]
fn a_type_error_is_an_err() {
    for p in &PRESETS[1..] {
        let e = run(value_of(p.file)).unwrap_err();
        assert!(e.contains("[]X_READ"), "{}: {e}", p.name);
    }
    let e = run(value_of(PRESETS[1].file)).unwrap_err();
    assert!(e.starts_with("error[xtln-type]"), "{e}");
    assert!(e.contains("the program reads ((Char, Box Char), (Char, Box Char), (Char, Float), (Char, Float), (Char, Int))"), "{e}");
    let e = run(value_of(PRESETS[3].file)).unwrap_err();
    assert!(e.contains("the field `period` where the example has `years`"), "{e}");
    // An Int where the schema has a Float: written 1 2 3, a column of Ints.
    let ints = value_of(DATA).replace("2.7675 1.0 67.86 5.2029 1.5237 0.3871 30.069 39.482 9.5371 19.191 0.7233", "3 1 68 5 2 0 30 39 10 19 1");
    assert!(run(&ints).unwrap_err().contains("error[xtln-type]"));
    // A quad in the text is refused: .xtln holds values only.
    assert!(run("[]N_GET 0").unwrap_err().contains("error[xtln]"));
}

#[test]
fn an_edited_table_runs() {
    // One more body: Haumea, a dwarf planet at 43.1 AU, 283 years.
    let t = value_of(DATA)
        .replace("\"Venus\"),", "\"Venus\" \"Haumea\"),")
        .replace("\"rocky\"),", "\"rocky\" \"dwarf\"),")
        .replace("0.7233),", "0.7233 43.116),")
        .replace("0.6152),", "0.6152 283.12),")
        .replace("6052)", "6052 780)");
    let r = run(&t).unwrap();
    assert_eq!(r.body.rows(), 12);
    assert_eq!(r.planets.rows(), 8);
    assert_eq!(r.sorted.column("name").text()[10], "Haumea");
}

#[test]
fn text_is_a_raw_string_for_x_etal() {
    assert_eq!(quoted("abc"), r#"r"abc""#);
    assert_eq!(quoted("a\"b\\c\nd\te"), "r#\"a\"b\\c\nd\te\"#");
    assert_eq!(quoted(r##"say "#hi"#"##), r###"r##"say "#hi"#"##"###);
    assert_eq!(quoted("x\r\ny"), "r\"x\ny\"");
    // X_eTaL reads each back as the text itself.
    for t in ["abc", "a\"b\\c\nd", r##"say "#hi"#"##, "(\"a\", 1)\n"] {
        let out = microscope::run::output(&format!("t := {}\nt_ally t\n", quoted(t)), 1).unwrap();
        assert_eq!(out[0].trim(), t.chars().count().to_string(), "{t}");
    }
    assert!(run("(1").is_err());
    let _ = Column::Text(vec![]);
}
