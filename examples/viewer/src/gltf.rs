use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelListing {
    /// A unique identifier for the  model
    pub name: String,
    /// UI friendly name of the model
    pub label: String,
    pub screenshot: String,
    // pub tags: Vec<Tag>,
    pub tags: Vec<String>,
    #[serde(alias = "variants")]
    pub flavors: HashMap<String, String>, // TODO: Can this be made more type safe?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub version: u32,
    pub tags: Vec<String>,
    pub screenshot: String,
    pub name: String,
    pub summary: String,
    pub legal: Vec<MetadataLicense>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataLicense {
    pub license: String,
    pub license_url: String,
    pub artist: String,
    pub owner: String,
    pub what: String,
    pub text: String,
    #[serde(default)]
    pub spdx: String,
}
