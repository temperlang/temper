//! `cached`, which backends' tests build their runtimes with once.
//!
//! - `threads_sharing_a_root_take_turns`: two threads that need the same
//!   stale root build it once between them, and neither empties it while
//!   the other builds there, as two tests needing Java's runtime did.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use std::{fs, thread};
use temper_be_testkit as kit;

#[test]
fn threads_sharing_a_root_take_turns() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cached-take-turns");
    let _ = fs::remove_dir_all(&root);
    let output = root.join("out");
    let builds = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                kit::cached(&root, "key", &[], &output, || {
                    builds.fetch_add(1, Ordering::SeqCst);
                    fs::create_dir_all(&output).unwrap();
                    // Long enough for the other thread to arrive.
                    thread::sleep(Duration::from_millis(300));
                    fs::write(output.join("made"), "made").unwrap();
                });
            });
        }
    });
    assert_eq!(builds.load(Ordering::SeqCst), 1);
    assert_eq!(fs::read_to_string(output.join("made")).unwrap(), "made");
}
