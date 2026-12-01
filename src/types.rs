#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Type {
    Int,
    Bool,
    String,
    Void,
}
impl Type {
    pub(crate) fn rust(self) -> &'static str {
        match self {
            Self::Int => "i32",
            Self::Bool => "bool",
            Self::String => "String",
            Self::Void => "()",
        }
    }
}
pub(crate) struct Expr {
    pub(crate) code: String,
    pub(crate) kind: Type,
}
