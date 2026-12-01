// com/admerpro/test_multifile/

// Keep the requested class name, including the Mutlifile spelling.
pub(crate) struct SecondMutlifile {}

impl SecondMutlifile {
    pub(crate) fn printMessage() -> () {
        println!("{}", String::from("Hello from SecondMutlifile"));
    }
    pub(crate) fn doubleValue(value: i32) -> i32 {
        return Self::twice(value);
    }
    fn twice(value: i32) -> i32 {
        return crate::com::admerpro::test_multifile::math::Calculations::timesTwo(value);
    }
}
