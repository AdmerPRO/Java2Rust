// test_java_code/

// Conditions, loops, and jumps are translated into Rust control flow.
pub struct ControlFlow {}

impl ControlFlow {
    fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut score: i32 = 75;
        if (score >= 90) {
            {
                println!("{}", String::from("grade = A"));
            }
        } else {
            if (score >= 60) {
                {
                    println!("{}", String::from("grade = B"));
                }
            } else {
                {
                    println!("{}", String::from("grade = C"));
                }
            }
        }
        // Logical AND, OR, and NOT can be combined with comparisons.
        let mut enabled: bool = true;
        let mut blocked: bool = false;
        if ((score >= 60) && enabled) {
            {
                println!("{}", String::from("AND = true"));
            }
        }
        if ((score >= 90) || enabled) {
            {
                println!("{}", String::from("OR = true"));
            }
        }
        if (!blocked) {
            {
                println!("{}", String::from("NOT = true"));
            }
        }
        if (((score >= 60) && enabled) || (!blocked)) {
            {
                println!("{}", String::from("combined = true"));
            }
        }
        // Short-circuit evaluation prevents division by zero.
        let mut zero: i32 = 0;
        if ((zero != 0) && ((10 / zero) > 1)) {
            {
                println!("{}", String::from("unreachable AND branch"));
            }
        }
        if ((zero == 0) || ((10 / zero) > 1)) {
            {
                println!("{}", String::from("short circuit = safe"));
            }
        }
        // Continue skips even numbers; break exits before printing five.
        {
            let mut i: i32 = 0;
            'java_loop_0: while (i < 6) {
                'java_loop_0_body: {
                    {
                        if ((i % 2) == 0) {
                            break 'java_loop_0_body;
                        }
                        if (i == 5) {
                            break 'java_loop_0;
                        }
                        println!("{}", format!("{}{}", String::from("for = "), i));
                    }
                }
                i += 1;
            }
        }
        let mut n: i32 = 0;
        'java_loop_1: while (n < 2) {
            {
                println!("{}", format!("{}{}", String::from("while = "), n));
                n += 1;
            }
        }
        // A do-while loop executes its body at least once.
        'java_loop_2: loop {
            'java_loop_2_body: {
                {
                    n -= 1;
                    if (n == 1) {
                        break 'java_loop_2_body;
                    }
                    println!("{}", format!("{}{}", String::from("do = "), n));
                }
            }
            if !(n > 0) {
                break 'java_loop_2;
            }
        }
    }
}

fn main() {
    ControlFlow::main();
}
