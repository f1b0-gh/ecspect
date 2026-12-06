//! Traffic conversion: independent values, source constraints, owners and replay.
#![forbid(unsafe_code)]
#[path = "network_traffic/network-traffic-advisories/tests.rs"]
mod advisories;
#[path = "network_traffic/network-traffic-complete/tests.rs"]
mod complete;
#[path = "network_traffic/network-traffic-native-routes/tests.rs"]
mod native_routes;
#[path = "network_traffic/network-traffic-native-scalar-compat/tests.rs"]
mod native_scalar_compat;
#[path = "network_traffic/network-traffic-propagation/tests.rs"]
mod propagation;
#[path = "network_traffic/network-traffic-temporal/tests.rs"]
mod temporal;
#[path = "network_traffic/network-traffic-wide-integers/tests.rs"]
mod wide_integers;
