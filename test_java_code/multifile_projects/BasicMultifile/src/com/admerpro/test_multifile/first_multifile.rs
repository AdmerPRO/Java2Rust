// com/admerpro/test_multifile/

// This class also calls a method declared in another file.
pub(crate) struct FirstMultifile {}

impl FirstMultifile {
    pub(crate) fn printMessage() -> () {
        println!(
            "{}",
            crate::com::admerpro::test_multifile::messages::Messages::firstGreeting()
        );
    }
    pub(crate) fn calculate(value: i32) -> i32 {
        return crate::com::admerpro::test_multifile::SecondMutlifile::doubleValue(value);
    }
}
