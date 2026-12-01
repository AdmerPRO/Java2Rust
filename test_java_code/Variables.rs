// test_java_code/

// Exercise variable declarations, assignments, and labeled output.
pub struct Variables {}

impl Variables {
    fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        // Integers, booleans, and strings map to their Rust equivalents.
        let mut a: i32 = 10;
        let mut b: i32 = (-3);
        let mut enabled: bool = true;
        let mut name: String = String::from("Rust");
        let mut copy: String = name.clone();
        println!("{}", a);
        println!("{}", format!("{}{}", String::from("a = "), a));
        println!("{}", format!("{}{}", String::from("b = "), b));
        println!("{}", format!("{}{}", String::from("enabled = "), enabled));
        println!("{}", format!("{}{}", String::from("name = "), name.clone()));
        println!("{}", format!("{}{}", String::from("copy = "), copy.clone()));
        println!(
            "{}",
            format!(
                "{}{}",
                format!(
                    "{}{}",
                    format!("{}{}", String::from("a = "), a),
                    String::from(", b = ")
                ),
                b
            )
        );
        println!("{}", format!("{}{}", String::from("sum = "), (a + b)));
        // Braces in Java string literals stay literal, rather than placeholders.
        println!("{}", format!("{}{}", String::from("a = {} "), a));
        a += 2;
        b = (a * 2);
        enabled = (!enabled);
        name = format!("{}{}", name, String::from("!"));
        println!("{}", format!("{}{}", String::from("a = "), a));
        println!("{}", format!("{}{}", String::from("b = "), b));
        println!("{}", format!("{}{}", String::from("enabled = "), enabled));
        println!("{}", format!("{}{}", String::from("name = "), name.clone()));
        println!("{}", format!("{}{}", String::from("copy = "), copy.clone()));
    }
}

fn main() {
    Variables::main();
}
