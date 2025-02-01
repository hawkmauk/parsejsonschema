use std::path::Path;
use std::io::Result;

use super::super::write_file;

pub struct CargoWriter {
    name: String,
    version: String,
    edition: String,
    serde: String,
    serde_json: String,
    uuid: String,
    chrono: String
}

impl CargoWriter {

    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            edition: "2021".to_string(),
            serde: "1.0".to_string(),
            serde_json: "1.0".to_string(),
            uuid: "1.12".to_string(),
            chrono: "0.4".to_string()
        }
    }

    pub fn write(&self, output_dir: &Path) -> Result<()> {
        let mut content = String::new();

        content.push_str(
            format!("[package]
name = \"{}\"
version = \"{}\"
edition = \"{}\"

[lib]
name = \"{}\"
path = \"src/lib.rs\"
crate-type = [\"cdylib\"]

[dependencies]
serde = {{ version = \"{}\", features = [\"derive\"] }}
serde_json = \"{}\"
chrono = {{ version = \"{}\", features = [\"serde\"] }}  # With serialization support

[dependencies.uuid]
version = \"{}\"
features = [
    \"serde\",             # UUIDs can be serialized and deserialized
    \"v4\",                # Lets you generate random UUIDs
    \"fast-rng\",          # Use a faster (but still sufficiently random) RNG
    \"macro-diagnostics\", # Enable better diagnostics for compile-time UUIDs
]
",
    self.name,
    self.version,
    self.edition,
    self.name,
    self.serde,
    self.serde_json,
    self.chrono,
    self.uuid
).as_ref()
        );
        
        write_file("cargo", "toml", output_dir, content)
    }
}
