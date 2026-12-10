//! RFC 664's layout benchmark: `benchmarks/layouts`' two libraries, one
//! encoding and decoding IHDR through its layout's generated codec, one
//! through a hand-written codec, built for each backend asked for and run
//! whole-process by the backend's own tools, alternating which goes first,
//! after a warm-up run of each. Prints each run's seconds; ignored, since
//! timings say nothing pass or fail:
//! `cargo test -p temper-driver --test bench_layouts -- --ignored --nocapture`,
//! with `BENCH_BACKENDS=py,js` to pick backends (py, js, lua, java by
//! default) and `BENCH_ROUNDS` rounds (5 by default).

use std::path::PathBuf;
use std::time::Instant;
use temper_driver::{Registry, build};
use temper_frontend::sources::Sources;

const LIBRARIES: [&str; 3] = ["layout-codec", "hand-codec", "startup"];

#[test]
#[ignore]
fn layout_benchmarks() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../benchmarks/layouts");
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-layouts");
    let names = std::env::var("BENCH_BACKENDS").unwrap_or_else(|_| "py,js,lua,java".into());
    let rounds: usize = std::env::var("BENCH_ROUNDS").map_or(5, |r| r.parse().unwrap());
    let registry = Registry::built_in();
    for name in names.split(',') {
        let backend = registry.get(name).unwrap();
        let options = build::Options {
            out_dir: Some(&out),
            ..build::Options::default()
        };
        let (mut said, mut errors) = (Vec::new(), Vec::new());
        let sources = Sources::standard();
        let built = build::build(&sources, root, &[backend], options, &mut said, &mut errors);
        let built = built.unwrap();
        assert!(built.ok(), "{}", String::from_utf8_lossy(&errors));
        let tools = backend.tools.unwrap();
        let dir = std::path::absolute(out.join(backend.name)).unwrap();
        let all: Vec<_> = LIBRARIES.iter().map(|l| built.tested(l, 0)).collect();
        if let Some(prepare) = tools.prepare {
            prepare(&dir, &all).unwrap();
        }
        let time = |library: usize| {
            let start = Instant::now();
            assert!((tools.run)(&dir, &all[library], &all).unwrap());
            start.elapsed().as_secs_f64()
        };
        for library in 0..LIBRARIES.len() {
            time(library);
        }
        for round in 0..rounds {
            let first = round % 2;
            let a = time(first);
            let b = time(1 - first);
            let startup = time(2);
            let (layout, hand) = match first {
                0 => (a, b),
                _ => (b, a),
            };
            println!(
                "{name} round {round}: layout {layout:.3}s hand {hand:.3}s startup {startup:.3}s, \
                 less startup: layout {:.3}s hand {:.3}s",
                layout - startup,
                hand - startup
            );
        }
    }
}
