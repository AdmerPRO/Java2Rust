// com/admerpro/test_multifile/math/

// This method is used through a static import in SecondMutlifile.
pub(crate) struct Calculations {}

impl Calculations {
    pub(crate) fn timesTwo(value: i32) -> i32 {
        return (value * 2);
    }
}
