use super::Server;
use crate::PulseClient;

/// A frontend holds a `Box<dyn Server>` and never names the client: the port must stay
/// object safe, and the client must implement it.
#[test]
fn the_client_implements_the_object_safe_port() {
    fn implements<T: Server>() {}
    implements::<PulseClient>();
    let none: Option<Box<dyn Server>> = None;
    assert!(none.is_none());
}
