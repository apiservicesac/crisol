#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteAttemptKey {
    ClientAddress,
    BodyText(&'static str),
}
