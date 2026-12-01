// com/admerpro/test_multifile/messages/

// Public methods can be imported by classes in other packages.
pub(crate) struct Messages {}

impl Messages {
    pub(crate) fn title() -> String {
        return String::from("Multifile project");
    }
    pub(crate) fn firstGreeting() -> String {
        return String::from("Hello from FirstMultifile");
    }
}
