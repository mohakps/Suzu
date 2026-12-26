//! Suzu core data model.
//!
//! Prototype gate 1 keeps this small: instance and profile manifests plus
//! the Minecraft version to Java major rule. Downloading, the compatibility
//! solver and process control land in later gates.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    Paper,
    Fabric,
}

impl Loader {
    pub fn label(self) -> &'static str {
        match self {
            Loader::Paper => "Paper",
            Loader::Fabric => "Fabric",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginSource {
    Modrinth,
    Hangar,
    Local,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginRef {
    pub name: String,
    pub source: PluginSource,
    pub version: String,
    /// Pinned plugins stay on this version during update solving.
    pub pinned: bool,
}

/// Written as `suzu.json` inside an instance folder.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceManifest {
    pub name: String,
    pub loader: Loader,
    pub mc_version: String,
    pub profile: Option<String>,
    pub ram_gb: u32,
    pub plugins: Vec<PluginRef>,
}

impl InstanceManifest {
    pub fn java_major(&self) -> Option<u32> {
        java_major_for_mc(&self.mc_version)
    }
}

/// A reusable server template. Profiles are user created; Suzu ships none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub loader: Loader,
    pub mc_version: Option<String>,
    pub ram_gb: u32,
    pub plugins: Vec<PluginRef>,
    /// `server.properties` key/value pairs applied at instance creation.
    pub properties: Vec<(String, String)>,
}

/// Required Java major version for a Minecraft version.
///
/// 26.x needs Java 25, 1.20.5 to 1.21.x needs 21, 1.17 to 1.20.4 needs 17,
/// 1.16.5 needs 16, 1.12 to 1.16.4 needs 11, older needs 8.
pub fn java_major_for_mc(mc_version: &str) -> Option<u32> {
    let mut parts = mc_version.trim().split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().unwrap_or("0").parse().ok()?;
    let patch: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);

    if major >= 26 {
        return Some(25);
    }
    if major != 1 {
        return None;
    }
    Some(match minor {
        21.. => 21,
        20 if patch >= 5 => 21,
        17..=20 => 17,
        16 if patch >= 5 => 16,
        12..=16 => 11,
        _ => 8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_major_mapping() {
        assert_eq!(java_major_for_mc("26.3"), Some(25));
        assert_eq!(java_major_for_mc("26.4.1"), Some(25));
        assert_eq!(java_major_for_mc("1.21.11"), Some(21));
        assert_eq!(java_major_for_mc("1.20.5"), Some(21));
        assert_eq!(java_major_for_mc("1.20.4"), Some(17));
        assert_eq!(java_major_for_mc("1.16.5"), Some(16));
        assert_eq!(java_major_for_mc("1.16.4"), Some(11));
        assert_eq!(java_major_for_mc("1.8.9"), Some(8));
        assert_eq!(java_major_for_mc("nonsense"), None);
    }

    #[test]
    fn manifest_serde_roundtrip() {
        let manifest = InstanceManifest {
            name: "Terralith".into(),
            loader: Loader::Paper,
            mc_version: "26.3".into(),
            profile: Some("Terralith".into()),
            ram_gb: 4,
            plugins: vec![PluginRef {
                name: "TAB".into(),
                source: PluginSource::Modrinth,
                version: "6.3.0".into(),
                pinned: false,
            }],
        };
        let json = serde_json::to_string(&manifest).unwrap();
        let back: InstanceManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(manifest, back);
        assert_eq!(back.java_major(), Some(25));
    }
}
