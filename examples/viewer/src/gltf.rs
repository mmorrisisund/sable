use std::collections::HashMap;

use gltf::{Gltf, scene::Transform};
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

pub struct Scene {
    pub roots: Vec<usize>,
    pub nodes: Vec<Node>,
    pub name: Option<String>,
}

impl Scene {
    pub fn from_gltf(gltf: &Gltf) -> Self {
        let mut nodes = Vec::new();

        for gltf_node in gltf.nodes() {
            let name = gltf_node
                .name()
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("Node_{}", gltf_node.index()));

            let mut node = Node {
                transform: gltf_node.transform(),
                parent: None,
                children: Vec::with_capacity(gltf_node.children().len()),
                name,
            };

            for child in gltf_node.children() {
                node.parent = Some(gltf_node.index());
                node.children.push(child.index());
            }

            nodes.push(node);
        }

        let scene = gltf
            .default_scene()
            .or_else(|| gltf.scenes().nth(0))
            .unwrap();

        let roots = scene.nodes().map(|n| n.index()).collect();
        let name = scene.name().map(ToString::to_string);

        Self { roots, nodes, name }
    }
}

pub struct Node {
    pub transform: Transform,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub name: String,
}
