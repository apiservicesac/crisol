/// What a route's attempts are counted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteAttemptKey {
    /// The client's address.
    ClientAddress,
    /// A text of the JSON body (`login`).
    BodyText(&'static str),
}
