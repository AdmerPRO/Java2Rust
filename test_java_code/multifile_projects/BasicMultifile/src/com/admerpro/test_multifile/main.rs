// com/admerpro/test_multifile/

// The entry point calls static methods from the other source files.
pub(crate) struct Main {}

impl Main {
    pub(crate) fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        println!("{}", String::from("Multifile project"));
        super::FirstMultifile::printMessage();
        super::SecondMutlifile::printMessage();
        let mut result: i32 = super::FirstMultifile::calculate(21);
        println!("{}", format!("{}{}", String::from("result = "), result));
    }
}
