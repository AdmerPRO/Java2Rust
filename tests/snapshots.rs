use std::{env, fs, path::Path, process::Command};

// Expected files are reviewed fixtures. Tests never regenerate or overwrite them.
#[test]
fn generated_files_match_saved_snapshots() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_java_code");
    let temporary = env::temp_dir().join(format!("java2rust-snapshots-{}", std::process::id()));
    fs::create_dir_all(&temporary).unwrap();
    let mut checked = 0;
    for entry in fs::read_dir(&fixtures).unwrap() {
        let source = entry.unwrap().path();
        if source
            .extension()
            .is_none_or(|extension| extension != "java")
        {
            continue;
        }
        let expected_path = source.with_extension("rs");
        let expected = fs::read_to_string(&expected_path).unwrap_or_else(|error| {
            panic!("Missing snapshot {}: {error}", expected_path.display())
        });
        let input = temporary.join(source.file_name().unwrap());
        fs::copy(&source, &input).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_Java2Rust"))
            .arg("--file")
            .arg(&input)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(
            result.stdout.is_empty(),
            "Generated code must not be printed"
        );
        let actual = fs::read_to_string(input.with_extension("rs")).unwrap();
        assert_eq!(
            actual,
            expected,
            "Snapshot mismatch for {}",
            source.display()
        );
        checked += 1;
    }
    assert!(checked >= 2, "Expected BasicsJava and Variables fixtures");
    fs::remove_dir_all(temporary).unwrap();
}
