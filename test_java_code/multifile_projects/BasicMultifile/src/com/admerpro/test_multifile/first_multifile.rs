// com/admerpro/test_multifile/

// This class also calls a method declared in another file.
pub(crate) struct FirstMultifile {}

impl FirstMultifile {
    pub(crate) fn printMessage() -> () {
        println!("{}", String::from("Hello from FirstMultifile"));
    }
    pub(crate) fn calculate(value: i32) -> i32 {
        return super::SecondMutlifile::doubleValue(value);
    }
}
