use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelListing {
    /// A unique identifier for the  model
    pub name: String,
    /// UI friendly name of the model
    pub label: String,
    pub screenshot: String,
    pub tags: Vec<Tag>,
    pub variants: HashMap<String, String>, // TODO: Can this be made more type safe?
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tag {
    Core,
    Extension,
    Issues,
    Showcase,
    Test,
    Testing,
    PbrTest,
    Video,
    Written,
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
