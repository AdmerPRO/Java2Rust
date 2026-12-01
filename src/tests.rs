mod control_flow;

use crate::{formatter::format_rust, parser::translate};
use std::{env, fs};
use std::{
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);

fn execute(java: &str) -> String {
    let rust = translate(java).expect("translation failed");
    let dir = env::temp_dir().join(format!(
        "java2rust-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.rs");
    let binary = dir.join("program");
    fs::write(&source, &rust).unwrap();
    let compiled = Command::new("rustc")
        .arg("--edition=2024")
        .arg("--crate-name=translated")
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}\n{rust}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let result = Command::new(&binary).output().unwrap();
    assert!(result.status.success());
    fs::remove_dir_all(dir).unwrap();
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn class_becomes_struct_with_associated_methods() {
    let rust = translate(include_str!("../test_java_code/BasicsJava.java")).unwrap();
    assert!(rust.starts_with("// test_java_code/\n\n"));
    assert!(rust.contains("pub struct BasicsJava {}\n\nimpl BasicsJava {"));
    assert!(rust.ends_with("fn main() {\n    BasicsJava::main();\n}\n"));
    let rust = translate(
        "class Helper { static int value() { return 7; } static int call() { return value(); } }",
    )
    .unwrap();
    assert!(rust.starts_with("struct Helper {}\n\nimpl Helper {"));
    assert!(rust.contains("Self::value()"));
    assert!(!rust.contains("fn main()"));
}

#[test]
fn generated_code_is_formatted() {
    let source = translate(include_str!("../test_java_code/BasicsJava.java")).unwrap();
    let formatted = format_rust(&source).unwrap();
    assert!(formatted.starts_with("// test_java_code/\n\n"));
    assert!(formatted.contains("pub struct BasicsJava {}"));
    assert!(formatted.contains("    fn main() {\n        let args:"));
    assert!(formatted.contains("\n        println!"));
    assert_eq!(format_rust(&formatted).unwrap(), formatted);
}

#[test]
fn comments_are_preserved_in_order_and_compile() {
    let java = r#"// file comment
        package com.test;
        /* class comment */
        class Test {
            // method comment
            static void main(String[] args) {
                // before instruction
                int x = 1 /* expression comment */ + 2;
                System.out.println(x); // trailing comment
                /* block end */
            }
            // impl end
        }
        // file end
    "#;
    let rust = format_rust(&translate(java).unwrap()).unwrap();
    let mut previous = 0;
    for comment in [
        "// file comment",
        "/* class comment */",
        "// method comment",
        "// before instruction",
        "/* expression comment */",
        "// trailing comment",
        "/* block end */",
        "// impl end",
        "// file end",
    ] {
        let index = rust
            .find(comment)
            .unwrap_or_else(|| panic!("missing {comment}: {rust}"));
        assert!(index >= previous);
        previous = index;
    }
    assert!(rust.find("// method comment").unwrap() < rust.find("fn main()").unwrap());
    assert_eq!(execute(java), "3\n");
}

#[test]
fn package_becomes_path_comment() {
    let rust = translate("package com.admerpro.test; public class Test {}").unwrap();
    assert!(rust.starts_with("// com/admerpro/test/\n\npub struct Test {}"));
    let rust = translate("class Test {}").unwrap();
    assert!(rust.starts_with("struct Test {}"));
}

#[test]
fn variables_example_compiles_and_prints_expected_values() {
    assert_eq!(
        execute(include_str!("../test_java_code/Variables.java")),
        concat!(
            "10\na = 10\nb = -3\nenabled = true\nname = Rust\ncopy = Rust\n",
            "a = 10, b = -3\nsum = 7\na = {} 10\n",
            "a = 12\nb = 24\nenabled = false\nname = Rust!\ncopy = Rust\n",
        )
    );
}

#[test]
fn original_example_compiles_and_runs() {
    assert_eq!(
        execute(include_str!("../test_java_code/BasicsJava.java")),
        "Hello World!\n"
    );
}
#[test]
fn expressions_scopes_methods_and_control_flow() {
    assert_eq!(
        execute(
            r#"
        public class Example {
            public static void main(String[] args) {
                int n = twice(2);
                String text = "result: ";
                String copy = text;
                text += n;
                System.out.println(text);
                System.out.println(copy + (1 + 2));
                while (n > 0) {
                    if (n % 2 == 0) System.out.print(n); else System.out.print(".");
                    n--;
                }
                System.out.println();
                { int n = 9; System.out.println(n); }
                System.out.println(n);
                boolean ok = true && !false;
                System.out.println(ok);
            }
            private static int twice(int x) { return x * 2; }
        }
    "#
        ),
        "result: 4\nresult: 3\n4.2.\n9\n0\ntrue\n"
    );
}
#[test]
fn comments_literals_and_left_associative_concatenation() {
    assert_eq!(
        execute(
            r#"
        /* comment */ class Example {
            public static void main(String[] args) {
                // punctuation inside strings stays untouched
                System.out.println("{ hello // world }\n\"ok\"");
                System.out.println(1 + 2 + "x" + 3 + 4);
            }
        }
    "#
        ),
        "{ hello // world }\n\"ok\"\n3x34\n"
    );
}
#[test]
fn unsupported_and_malformed_input_is_rejected() {
    for java in [
        "class A { int field = 1; }",
        "class A { public void method() {} }",
        "class A { static void main(String[] args) { switch (1) {} } }",
        "class A { static void main(String[] args) { System.out.println(missing); } }",
        "class A { static void main(String[] args) {",
        "class A {} class B {}",
        "/* unclosed",
        "class A { static String x() { return \"unclosed; } }",
    ] {
        assert!(translate(java).is_err(), "accepted: {java}");
    }
}
