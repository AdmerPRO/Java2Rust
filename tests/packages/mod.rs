use super::{Command, temporary};
use std::{fs, path::PathBuf};

fn generate(
    name: &str,
    sources: &[(&str, &str)],
    main: Option<&str>,
) -> (PathBuf, std::process::Output) {
    let project = temporary(name);
    for (file, source) in sources {
        let path = project.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_Java2Rust"));
    command.arg("--project").arg(&project);
    if let Some(main) = main {
        command.arg("--main").arg(main);
    }
    (project, command.output().unwrap())
}

fn execute(name: &str, sources: &[(&str, &str)], main: Option<&str>) -> String {
    let (project, generated) = generate(name, sources, main);
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    assert!(generated.stdout.is_empty());
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--offline", "--manifest-path"])
        .arg(project.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(project.join("target"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::remove_dir_all(project).unwrap();
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn imports_wildcards_static_imports_and_qualified_calls() {
    assert_eq!(
        execute(
            "package-imports",
            &[
                (
                    "app/Main.java",
                    "package app; import tools.Numbers; import words.*; import static tools.Numbers.doubleValue; import static flags.Checks.*; public class Main { public static void main(String[] args) { System.out.println(Numbers.value()); System.out.println(Message.text()); System.out.println(doubleValue(21)); System.out.println(positive(4)); System.out.println(left.Helper.value() + right.Helper.value()); } }"
                ),
                (
                    "tools/Numbers.java",
                    "package tools; public class Numbers { public static int value() { return 7; } public static int doubleValue(int n) { return n * 2; } }"
                ),
                (
                    "words/Message.java",
                    "package words; public class Message { public static String text() { return \"hello\"; } }"
                ),
                (
                    "flags/Checks.java",
                    "package flags; public class Checks { public static boolean positive(int n) { return n > 0; } }"
                ),
                (
                    "left/Helper.java",
                    "package left; public class Helper { public static String value() { return \"left\"; } }"
                ),
                (
                    "right/Helper.java",
                    "package right; public class Helper { public static String value() { return \"right\"; } }"
                ),
            ],
            None
        ),
        "7\nhello\n42\ntrue\nleftright\n"
    );
}

#[test]
fn explicit_imports_win_over_same_package_and_wildcard_classes() {
    assert_eq!(
        execute(
            "import-precedence",
            &[
                (
                    "app/Main.java",
                    "package app; import left.Helper; import right.*; public class Main { public static void main(String[] args) { System.out.println(Helper.value()); } }"
                ),
                (
                    "app/Helper.java",
                    "package app; class Helper { static int value() { return 1; } }"
                ),
                (
                    "left/Helper.java",
                    "package left; public class Helper { public static int value() { return 2; } }"
                ),
                (
                    "right/Helper.java",
                    "package right; public class Helper { public static int value() { return 3; } }"
                ),
            ],
            None
        ),
        "2\n"
    );
}

#[test]
fn default_package_and_package_module_collisions_compile() {
    assert_eq!(
        execute(
            "default-package",
            &[
                (
                    "Main.java",
                    "public class Main { public static void main(String[] args) { System.out.println(Helper.value()); } }"
                ),
                (
                    "Helper.java",
                    "class Helper { static int value() { return 5; } }"
                ),
            ],
            None
        ),
        "5\n"
    );
    assert_eq!(
        execute(
            "module-collision",
            &[
                (
                    "p/Main.java",
                    "package p; public class Main { public static void main(String[] args) { System.out.println(Util.value() + p.util.Helper.value()); } }"
                ),
                (
                    "p/Util.java",
                    "package p; class Util { static int value() { return 2; } }"
                ),
                (
                    "p/util/Helper.java",
                    "package p.util; public class Helper { public static int value() { return 3; } }"
                ),
            ],
            None
        ),
        "5\n"
    );
}

#[test]
fn multiple_entry_points_require_selection() {
    let sources = [
        (
            "a/Main.java",
            "package a; public class Main { public static void main(String[] args) { System.out.println(1); } }",
        ),
        (
            "b/Main.java",
            "package b; public class Main { public static void main(String[] args) { System.out.println(2); } }",
        ),
    ];
    let (project, result) = generate("ambiguous-main", &sources, None);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--main"));
    assert!(!project.join("Cargo.toml").exists());
    fs::remove_dir_all(project).unwrap();
    assert_eq!(execute("selected-main", &sources, Some("b.Main")), "2\n");
}

#[test]
fn invalid_imports_ambiguity_and_access_are_rejected() {
    for (name, imports, expression, helper, expected) in [
        (
            "unknown-import",
            "import missing.Helper;",
            "1",
            "public class Helper { public static int value() { return 1; } }",
            "Unknown",
        ),
        (
            "missing-import",
            "",
            "Helper.value()",
            "public class Helper { public static int value() { return 1; } }",
            "Unknown",
        ),
        (
            "private-cross-package",
            "import helpers.Helper;",
            "Helper.value()",
            "public class Helper { private static int value() { return 1; } }",
            "accessible",
        ),
        (
            "package-method",
            "import helpers.Helper;",
            "Helper.value()",
            "public class Helper { static int value() { return 1; } }",
            "accessible",
        ),
        (
            "protected-method",
            "import helpers.Helper;",
            "Helper.value()",
            "public class Helper { protected static int value() { return 1; } }",
            "accessible",
        ),
        (
            "package-class",
            "import helpers.Helper;",
            "Helper.value()",
            "class Helper { public static int value() { return 1; } }",
            "accessible",
        ),
        (
            "ambiguous-wildcard",
            "import helpers.*; import other.*;",
            "Helper.value()",
            "public class Helper { public static int value() { return 1; } }",
            "Ambiguous",
        ),
        (
            "duplicate-import",
            "import helpers.Helper; import other.Helper;",
            "1",
            "public class Helper { public static int value() { return 1; } }",
            "Conflicting",
        ),
        (
            "ambiguous-static",
            "import static helpers.Helper.*; import static other.Helper.*;",
            "value()",
            "public class Helper { public static int value() { return 1; } }",
            "Ambiguous",
        ),
        (
            "wildcard-subpackage",
            "import helpers.*;",
            "Nested.value()",
            "public class Helper { public static int value() { return 1; } }",
            "Unknown",
        ),
    ] {
        let main = format!(
            "package app; {imports} public class Main {{ public static void main(String[] args) {{ System.out.println({expression}); }} }}"
        );
        let helper = format!("package helpers; {helper}");
        let (project, output) = generate(
            name,
            &[
                ("app/Main.java", &main),
                ("helpers/Helper.java", &helper),
                (
                    "other/Helper.java",
                    "package other; public class Helper { public static int value() { return 2; } }",
                ),
                (
                    "helpers/nested/Nested.java",
                    "package helpers.nested; public class Nested { public static int value() { return 3; } }",
                ),
            ],
            None,
        );
        assert!(!output.status.success(), "accepted: {name}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!project.join("Cargo.toml").exists());
        fs::remove_dir_all(project).unwrap();
    }
}

#[test]
fn static_import_precedence_and_local_methods() {
    let helpers = [
        (
            "left/Helper.java",
            "package left; public class Helper { public static int value() { return 2; } }",
        ),
        (
            "right/Helper.java",
            "package right; public class Helper { public static int value() { return 3; } }",
        ),
    ];
    assert_eq!(
        execute(
            "static-precedence",
            &[
                (
                    "app/Main.java",
                    "package app; import static left.Helper.value; import static right.Helper.*; public class Main { public static void main(String[] args) { System.out.println(value()); } }"
                ),
                helpers[0],
                helpers[1],
            ],
            None
        ),
        "2\n"
    );
    assert_eq!(
        execute(
            "local-method-precedence",
            &[
                (
                    "app/Main.java",
                    "package app; import static left.Helper.value; public class Main { public static void main(String[] args) { System.out.println(value()); } private static int value() { return 9; } }"
                ),
                helpers[0],
            ],
            None
        ),
        "9\n"
    );
}

#[test]
fn package_keywords_and_root_main_package_compile() {
    assert_eq!(
        execute(
            "rust-package-keywords",
            &[
                (
                    "app/Main.java",
                    "package app; import main.mod.type.Helper; public class Main { public static void main(String[] args) { System.out.println(Helper.value() + com.self.Other.value()); } }"
                ),
                (
                    "main/mod/type/Helper.java",
                    "package main.mod.type; public class Helper { public static int value() { return 6; } }"
                ),
                (
                    "com/self/Other.java",
                    "package com.self; public class Other { public static int value() { return 1; } }"
                ),
            ],
            None
        ),
        "7\n"
    );
}
