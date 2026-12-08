/// Who may call a module route; the server checks it before the route runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteAccess {
    /// Anyone, without a session (Odoo's `auth='public'`): signup links,
    /// password resets.
    Public,
    /// A browser whose session still waits for its second factor: the
    /// route gets the session's user, and every call counts against the
    /// address's second factor attempts.
    PendingSession,
}
