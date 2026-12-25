//! The SQL shown in the documentation is the SQL the examples produce.
//!
//! Every `sql` block follows a Rust example whose hidden line asserts the
//! compiled SQL, and that doctest checks the compiler. This test checks that the
//! block a reader sees says the same.

use std::{fs, path::Path};

fn check(path: &Path, checked: &mut usize) {
    // ---------- Traverse directories
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            check(&entry.unwrap().path(), checked);
        }
        return;
    }

    // ---------- Read and normalize source lines
    let source = fs::read_to_string(path).unwrap();
    let is_rust = path.extension().is_some_and(|extension| extension == "rs");
    let mut lines = source.lines().map(|line| {
        if !is_rust {
            return line;
        }
        // Anything that is not a doc comment ends the current example.
        match line.trim_start().strip_prefix("///") {
            Some(doc) => doc.strip_prefix(' ').unwrap_or(doc),
            None => "<code>",
        }
    });

    // ---------- Check documented SQL against assertions
    let mut asserted = None;
    while let Some(line) = lines.next() {
        if line.starts_with("# assert") {
            asserted = line
                .split_once("r#\"")
                .and_then(|(_, rest)| rest.split_once("\"#"))
                .map(|(sql, _)| sql);
        } else if line == "```sql" {
            let shown = lines.next();
            assert!(asserted.is_some(), "{path:?}: unchecked SQL {shown:?}");
            assert_eq!(shown, asserted.take(), "{path:?}");
            assert_eq!(lines.next(), Some("```"), "{path:?}: one line of SQL");
            *checked += 1;
        } else if line == "<code>" {
            asserted = None;
        }
    }
}

#[test]
fn documented_sql_matches_the_compiler() {
    let mut checked = 0;
    check(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src/builder"),
        &mut checked,
    );
    assert!(checked > 100, "only {checked} examples were found");
}
