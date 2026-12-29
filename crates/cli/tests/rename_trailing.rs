//! `extract --rename-trailing`: a name ending in a dot or space, which Windows
//! cannot create, gets `_` in place of each, without taking a name the
//! archive already has.

mod common;

use std::path::Path;

use common::*;
use tempfile::TempDir;

fn files(list: &[(&str, &str)]) -> Files {
    list.iter()
        .map(|(name, data)| (name.to_string(), data.as_bytes().to_vec()))
        .collect()
}

fn archived() -> Files {
    files(&[
        ("Takeout/videos /a.json", "1"),
        ("Takeout/videos /b.json", "2"),
        ("Takeout/videos_/c.json", "3"),
        ("notes.. ", "4"),
        ("plain.txt", "5"),
    ])
}

fn extracted() -> Files {
    files(&[
        ("Takeout/videos_ (2)/a.json", "1"),
        ("Takeout/videos_ (2)/b.json", "2"),
        ("Takeout/videos_/c.json", "3"),
        ("notes___", "4"),
        ("plain.txt", "5"),
    ])
}

fn run(archive: &Path, out: &Path, env: &[(&str, &str)]) -> std::process::Output {
    let (a, o) = (archive.to_str().unwrap(), out.to_str().unwrap());
    let args = [
        "extract",
        a,
        "-o",
        o,
        "--keep-free",
        "0",
        "--yes",
        "--rename-trailing",
    ];
    hatchzip(&args, env)
}

#[test]
fn names_ending_in_a_dot_or_space_are_written_with_underscores() {
    let tmp = TempDir::new().unwrap();
    let archive = zip_of(tmp.path(), "a.zip", &archived());
    let out = tmp.path().join("out");

    let done = run(&archive, &out, &[]);
    assert_ok(&done);
    let said = String::from_utf8_lossy(&done.stdout);
    assert!(said.contains("is written as"), "{said}");
    assert_tree(&out, &extracted());
    assert_consumed(&archive);
}

#[test]
fn a_resumed_run_keeps_the_names_it_began_with() {
    for point in ["after-extract", "after-journal"] {
        let tmp = TempDir::new().unwrap();
        let archive = zip_of(tmp.path(), "a.zip", &archived());
        let out = tmp.path().join("out");

        let crashed = run(
            &archive,
            &out,
            &[
                ("HATCHZIP_BATCH_ENTRIES", "1"),
                ("HATCHZIP_CRASH_AT", point),
                ("HATCHZIP_CRASH_AFTER", "3"),
            ],
        );
        assert!(aborted(&crashed), "{point} should have crashed");

        // Without the option: the journal has the names.
        assert_ok(&extract(&archive, &out, &[]));
        assert_tree(&out, &extracted());
        assert_consumed(&archive);
    }
}
