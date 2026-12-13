//! Create one reproducible developer example in a fresh directory.
mod bundle;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("expected an output directory")?;
    bundle::write_bundle(std::path::Path::new(&output), "n + 0 = n", "rfl")
}
