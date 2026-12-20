use serde::{Deserialize, Serialize};

/// Expected JSON payload from `{address}:{port}/aps/v1/health` (with sensible defaults)
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HealthEndpointResponse {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub player_count: Option<u32>,
    #[serde(default)]
    pub max_players: Option<u32>,
    #[serde(default)]
    pub hero_image_url: Option<String>,
    #[serde(default)]
    pub ratings: Vec<String>,
    #[serde(default)]
    pub environment: Vec<String>,
}

/// Normalized server preview model stored in wizard state after a successful `/aps/v1/health` call
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProbedServerInfo {
    pub display_name: String,
    pub player_count: u32,
    pub max_players: u32,
    pub status: String,
    pub hero_image_url: String,
    pub ratings: Vec<String>,
    pub environment: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClusterOption {
    pub id: i32,
    pub name: String,
    pub short_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HmacKeyOption {
    pub id: String,
    pub label: String,
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TopologyOptionsDto {
    pub clusters: Vec<ClusterOption>,
    pub existing_tags: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateGameServerInput {
    pub address: String,
    pub port: u16,
    pub display_name: String,
    pub hmac_key_id: String,
    pub cluster_id: Option<i32>,
    pub tags: Vec<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AddServerFormOptions {
    pub hmac_keys: Vec<HmacKeyOption>,
    pub clusters: Vec<ClusterOption>,
    pub existing_tags: Vec<String>,
}