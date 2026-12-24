use std::collections::HashMap;

use serde::{Deserialize, Serialize};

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

// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
// #[serde(rename_all = "lowercase")]
// pub enum Tag {
//     Core,
//     Extension,
//     Issues,
//     Showcase,
//     Test,
//     Testing,
//     PbrTest,
//     Video,
//     Written,
// }

// impl std::fmt::Display for Tag {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{self:?}")
//     }
// }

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
    pub spdx: String,
}
// {
//   "version": 2,
//   "legal": [
//     {
//       "license": "CC-BY-4.0",
//       "licenseUrl": "https://creativecommons.org/licenses/by/4.0/legalcode",
//       "artist": "MaterialX Project",
//       "year": "2020",
//       "owner": "ASWF",
//       "what": "Original model",
//       "text": "Creative Commons Attribution 4.0 International",
//       "spdx": "CC-BY-4.0",
//       "icon": "https://licensebuttons.net/l/by/4.0/88x31.png"
//     },
//     {
//       "license": "CC-BY-4.0",
//       "licenseUrl": "https://creativecommons.org/licenses/by/4.0/legalcode",
//       "artist": "Ed Mackey",
//       "year": "2022",
//       "owner": "Ed Mackey",
//       "what": "Conversion to glTF",
//       "text": "Creative Commons Attribution 4.0 International",
//       "spdx": "CC-BY-4.0",
//       "icon": "https://licensebuttons.net/l/by/4.0/88x31.png"
//     }
//   ],
//   "tags": [
//     "showcase",
//     "video",
//     "extension"
//   ],
//   "screenshot": "screenshot/screenshot.jpg",
//   "name": "A Beautiful Game",
//   "path": "./Models/ABeautifulGame",
//   "summary": "Chess set using transmission and volume.",
//   "createReadme": true
// }
