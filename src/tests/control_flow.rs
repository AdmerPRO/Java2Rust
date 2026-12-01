use super::{execute, translate};

#[test]
fn conditions_else_if_and_nearest_else() {
    assert_eq!(
        execute(
            r#"
        class Conditions {
            static void main(String[] args) {
                int score = 75;
                if (score >= 90) System.out.println("A");
                else if (score >= 60 && score < 90) System.out.println("B");
                else System.out.println("C");
                if (true)
                    if (false) System.out.println("wrong");
                    else System.out.println("nearest else");
                if (false || !false) { System.out.println("logic"); }
            }
        }
    "#
        ),
        "B\nnearest else\nlogic\n"
    );
}

#[test]
fn for_continue_runs_update_and_break_skips_it() {
    assert_eq!(
        execute(
            r#"
        class Loops {
            static void main(String[] args) {
                int attempts = 0;
                int i = 0;
                for (; i < 5; i++) {
                    attempts++;
                    if (attempts > 10) break;
                    if (i == 1) continue;
                    if (i == 3) break;
                    System.out.println(i);
                }
                System.out.println("i = " + i);
                System.out.println("attempts = " + attempts);
                for (int n = 3; n > 0; --n) System.out.print(n);
                System.out.println();
                for (;;) { System.out.println("once"); break; }
            }
        }
    "#
        ),
        "0\n2\ni = 3\nattempts = 4\n321\nonce\n"
    );
}

#[test]
fn nested_loops_target_the_innermost_loop() {
    assert_eq!(
        execute(
            r#"
        class Nested {
            static void main(String[] args) {
                for (int i = 0; i < 2; i += 1) {
                    int n = 0;
                    while (n < 4) {
                        ++n;
                        if (n == 1) continue;
                        if (n == 3) break;
                        System.out.println("i = " + i + ", n = " + n);
                    }
                }
                int i = 0;
                System.out.println("outside = " + i);
            }
        }
    "#
        ),
        "i = 0, n = 2\ni = 1, n = 2\noutside = 0\n"
    );
}

#[test]
fn do_while_runs_once_and_continue_checks_condition() {
    assert_eq!(
        execute(
            r#"
        class PostCondition {
            static void main(String[] args) {
                int n = 0;
                do { n++; } while (false);
                System.out.println("once = " + n);
                n = 0;
                do {
                    n++;
                    if (n > 10) break;
                    if (n < 3) continue;
                    System.out.println("wrong");
                } while (n < 2);
                System.out.println("continued = " + n);
                do { break; } while (true);
            }
        }
    "#
        ),
        "once = 1\ncontinued = 2\n"
    );
}

#[test]
fn invalid_control_flow_is_rejected() {
    for statement in [
        "if (1) {}",
        "while (1) {}",
        "do {} while (1);",
        "for (; 1;) {}",
        "break;",
        "continue;",
        "for (int i = 0; i < 2; i++) {} System.out.println(i);",
        "for (int i = 0; i < 2; i++ {}",
        "do {} while (true)",
        "while (true) { break outer; }",
    ] {
        let source =
            format!("class Invalid {{ static void main(String[] args) {{ {statement} }} }}");
        assert!(translate(&source).is_err(), "accepted: {source}");
    }
}

#[test]
fn control_flow_example_compiles_and_runs() {
    assert_eq!(
        execute(include_str!("../../test_java_code/ControlFlow.java")),
        concat!(
            "grade = B\nAND = true\nOR = true\nNOT = true\ncombined = true\n",
            "short circuit = safe\nfor = 1\nfor = 3\nwhile = 0\nwhile = 1\ndo = 0\n",
        )
    );
}
