use typed_data_web::micro::{run, value_of, DATA};

#[test]
#[ignore = "timing: cargo test --release -- --ignored --nocapture"]
fn timings() {
    for _ in 0..3 {
        let t = std::time::Instant::now();
        run(value_of(DATA)).unwrap();
        eprintln!("the pipeline on planets.xtln: {:?}", t.elapsed());
    }
}
