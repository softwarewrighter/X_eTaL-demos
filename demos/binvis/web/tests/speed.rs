use std::sync::Arc;

use binvis_web::micro::{run, Ask, MAX_BYTES, SAMPLES};

#[test]
#[ignore = "timing: cargo test --release -- --ignored --nocapture"]
fn timings() {
    let noise: Vec<u8> = (0..MAX_BYTES as u64).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    let mut files: Vec<(&str, Vec<u8>)> = SAMPLES.iter().map(|s| (s.name, s.bytes.to_vec())).collect();
    files.push(("16 KB", noise));
    for (name, bytes) in files {
        let n = bytes.len();
        let a = Ask { name: "f.bin".into(), bytes: Arc::new(bytes), offset: 0 };
        let t = std::time::Instant::now();
        run(&a).unwrap();
        eprintln!("{name} ({n} bytes): {:?}", t.elapsed());
    }
}
