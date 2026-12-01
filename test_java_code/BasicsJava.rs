// test_java_code/

// A simple example of converting a Java class to a Rust struct.
pub struct BasicsJava {}

impl BasicsJava {
    /* Program entry point.
    The method will be placed in the impl BasicsJava block. */
    fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        // Print a greeting to standard output.
        println!("{}", String::from("Hello World!"));
        // The string contents remain unchanged.
        /* End of the example. */
    }
}

fn main() {
    BasicsJava::main();
}
