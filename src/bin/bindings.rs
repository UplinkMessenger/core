//! Writes the generated Dart binding part files and src/contract.rs. `make` runs it.
fn main() -> std::io::Result<()> {
    let files = uplink_core::bindings::dart_files();
    std::fs::write(uplink_core::bindings::CONTRACT_RS, uplink_core::bindings::contract_rs())?;
    let mut combined = String::new();
    for (path, content) in &files {
        std::fs::write(path, content)?;
        combined.push_str(content);
        combined.push('\n');
    }
    let refused = uplink_core::bindings::refused(&combined);
    if refused.is_empty() { Ok(()) } else { Err(std::io::Error::other(format!("Dart refuses two of one name: {refused:?}"))) }
}
