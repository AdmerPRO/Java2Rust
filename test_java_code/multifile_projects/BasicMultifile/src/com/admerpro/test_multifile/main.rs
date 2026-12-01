// com/admerpro/test_multifile/

// The entry point calls static methods from the other source files.
pub(crate) struct Main {}

impl Main {
    pub(crate) fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        println!(
            "{}",
            crate::com::admerpro::test_multifile::messages::Messages::title()
        );
        crate::com::admerpro::test_multifile::FirstMultifile::printMessage();
        crate::com::admerpro::test_multifile::SecondMutlifile::printMessage();
        let mut result: i32 = crate::com::admerpro::test_multifile::FirstMultifile::calculate(21);
        println!("{}", format!("{}{}", String::from("result = "), result));
    }
}
