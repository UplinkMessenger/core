//! Writes dart/lib/src/core.g.dart, the Dart side of the core. `make` runs it.
fn main() -> std::io::Result<()> {
    std::fs::write(uplink_core::bindings::DART, uplink_core::bindings::dart())
}
