use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn temporary(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("java2rust-multifile-{}-{name}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn snapshot_entries(directory: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name != "target" && name != "Cargo.lock")
        .collect();
    names.sort();
    names
}

fn assert_snapshot_tree(expected: &Path, actual: &Path) {
    assert_eq!(
        snapshot_entries(expected),
        snapshot_entries(actual),
        "Generated file tree differs at {}",
        actual.display()
    );
    for entry in fs::read_dir(expected).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "target" || name == "Cargo.lock" {
            continue;
        }
        let output = actual.join(&name);
        if entry.file_type().unwrap().is_dir() {
            assert_snapshot_tree(&entry.path(), &output);
        } else {
            assert_eq!(
                fs::read_to_string(entry.path()).unwrap(),
                fs::read_to_string(&output).unwrap(),
                "Snapshot mismatch: {}",
                output.display()
            );
        }
    }
}

fn copy_java_sources(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let output = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_java_sources(&entry.path(), &output);
        } else if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "java")
        {
            fs::copy(entry.path(), output).unwrap();
        }
    }
}

fn assert_project_snapshot(expected: &Path, actual: &Path) {
    assert_eq!(
        fs::read_to_string(expected.join("Cargo.toml")).unwrap(),
        fs::read_to_string(actual.join("Cargo.toml")).unwrap()
    );
    assert_snapshot_tree(&expected.join("src"), &actual.join("src"));
}

#[test]
fn multifile_project_matches_snapshot_and_runs() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let temp = temporary("success");
    let fixture = repository.join("test_java_code/multifile_projects/BasicMultifile");
    let project = temp.join("BasicMultifile");
    copy_java_sources(&fixture.join("com"), &project.join("com"));
    let result = Command::new(env!("CARGO_BIN_EXE_Java2Rust"))
        .current_dir(&temp)
        .arg("--project")
        .arg(&project)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    assert_project_snapshot(&fixture, &project);
    assert_snapshot_tree(&fixture.join("com"), &project.join("com"));
    assert!(!temp.join("multifile_projects").exists());
    // Explicit destinations produce the same project as the default layout.
    let custom = temp.join("custom-output");
    let result = Command::new(env!("CARGO_BIN_EXE_Java2Rust"))
        .arg("--project")
        .arg(&project)
        .arg("--output")
        .arg(&custom)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    assert_project_snapshot(&project, &custom);
    let result = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--offline", "--manifest-path"])
        .arg(project.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(temp.join("build"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "Multifile project\nHello from FirstMultifile\nHello from SecondMutlifile\nresult = 42\n"
    );
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn invalid_projects_are_rejected_before_writing() {
    for (name, sources) in [
        ("empty", vec![]),
        (
            "no-package",
            vec![(
                "Main.java",
                "class Main { public static void main(String[] args) {} }",
            )],
        ),
        (
            "argument-count",
            vec![
                (
                    "Main.java",
                    "package example; class Main { public static void main(String[] args) { Helper.value(); } }",
                ),
                (
                    "Helper.java",
                    "package example; class Helper { public static void value(int n) {} }",
                ),
            ],
        ),
        (
            "missing-main",
            vec![(
                "Helper.java",
                "package example; class Helper { static int value() { return 1; } }",
            )],
        ),
        (
            "unknown-method",
            vec![
                (
                    "Main.java",
                    "package example; class Main { public static void main(String[] args) { Helper.missing(); } }",
                ),
                (
                    "Helper.java",
                    "package example; class Helper { public static void value() {} }",
                ),
            ],
        ),
        (
            "private-method",
            vec![
                (
                    "Main.java",
                    "package example; class Main { public static void main(String[] args) { Helper.secret(); } }",
                ),
                (
                    "Helper.java",
                    "package example; class Helper { private static void secret() {} }",
                ),
            ],
        ),
        (
            "argument-type",
            vec![
                (
                    "Main.java",
                    "package example; class Main { public static void main(String[] args) { Helper.value(true); } }",
                ),
                (
                    "Helper.java",
                    "package example; class Helper { public static void value(int n) {} }",
                ),
            ],
        ),
        (
            "different-packages",
            vec![
                (
                    "Main.java",
                    "package example; class Main { public static void main(String[] args) {} }",
                ),
                ("Helper.java", "package other; class Helper {}"),
            ],
        ),
    ] {
        let temp = temporary(name);
        let input = temp.join("java");
        fs::create_dir_all(&input).unwrap();
        for (file, source) in sources {
            fs::write(input.join(file), source).unwrap();
        }
        let output = temp.join("output");
        let result = Command::new(env!("CARGO_BIN_EXE_Java2Rust"))
            .arg("--project")
            .arg(&input)
            .arg("--output")
            .arg(&output)
            .output()
            .unwrap();
        assert!(!result.status.success(), "accepted invalid project: {name}");
        assert!(!output.exists(), "invalid project wrote output: {name}");
        fs::remove_dir_all(temp).unwrap();
    }
}
