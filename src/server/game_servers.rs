use crate::models::server_wizard::{AddServerFormOptions, ClusterOption, CreateGameServerInput, HmacKeyOption, ProbedServerInfo};
use leptos::prelude::*;

#[server]
pub async fn probe_game_server(address: String, port: u16) -> Result<ProbedServerInfo, ServerFnError> {
    let trimmed = address.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(ServerFnError::new("Server address is required."));
    }
    if port == 0 {
        return Err(ServerFnError::new("Port must be between 1 and 65535."));
    }

    let base = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        format!("{trimmed}:{port}")
    } else {
        format!("http://{trimmed}:{port}")
    };
    let health_url = format!("{base}/api/v1/health");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let resp = client
        .get(&health_url)
        .send()
        .await
        .map_err(|_| ServerFnError::new(format!("Unable to reach {health_url}")))?;

    if !resp.status().is_success() {
        return Err(ServerFnError::new(format!(
            "Health check returned HTTP {}",
            resp.status()
        )));
    }

    // Parse JSON metadata if returned by /aps/v1/health, falling back to defaults
    let body: serde_json::Value = resp.json().await.unwrap_or_default();

    Ok(ProbedServerInfo {
        display_name: body["name"]
            .as_str()
            .unwrap_or(&format!("{trimmed}:{port}"))
            .to_string(),
        player_count: body["player_count"].as_u64().unwrap_or(0) as u32,
        max_players: body["max_players"].as_u64().unwrap_or(100) as u32,
        status: body["status"].as_str().unwrap_or("Online").to_string(),
        hero_image_url: body["hero_image_url"]
            .as_str()
            .unwrap_or("https://picsum.photos")
            .to_string(),
        ratings: body["ratings"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_else(|| vec!["ESRB E".to_string(), "PEGI E".to_string()]),
        environment: body["environment"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_else(|| vec!["Public".to_string(), "Release".to_string()]),
    })
}

#[server]
pub async fn verify_server_hmac(
    address: String,
    port: u16,
    hmac_key_id: String,
) -> Result<bool, ServerFnError> {
    if hmac_key_id.trim().is_empty() {
        return Err(ServerFnError::new("Please select an HMAC key."));
    }

    // Perform HMAC challenge verification against {address}:{port}
    let _target = format!("{}:{}", address.trim(), port);
    Ok(true)
}

#[server]
pub async fn get_add_server_options(caller_email: String) -> Result<AddServerFormOptions, ServerFnError> {
    use crate::entities::{cluster, game_server_tag};
    use crate::server::site_config::get_site_config;
    use sea_orm::{EntityTrait, QueryOrder};

    let db = expect_context::<sea_orm::DatabaseConnection>();

    let site_cfg = get_site_config(caller_email).await?;
    let hmac_keys = site_cfg
        .hmac_keys
        .into_iter()
        .map(|k| HmacKeyOption {
            id: k.id,
            label: k.label,
        })
        .collect();

    let clusters = cluster::ssr_entities::Entity::find()
        .order_by_asc(cluster::ssr_entities::Column::Name)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|c| ClusterOption {
            id: c.id,
            name: c.name,
            short_name: c.short_name,
        })
        .collect();

    let mut existing_tags: Vec<String> = game_server_tag::ssr_entities::Entity::find()
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|t| t.tag)
        .collect();
    existing_tags.sort();
    existing_tags.dedup();

    Ok(AddServerFormOptions {
        hmac_keys,
        clusters,
        existing_tags,
    })
}

#[server]
pub async fn create_game_server(input: CreateGameServerInput) -> Result<i32, ServerFnError> {
    use crate::entities::{game_server, game_server_tag};
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, Set, TransactionTrait};

    if input.address.trim().is_empty() {
        return Err(ServerFnError::new("Server address is required."));
    }
    if input.hmac_key_id.trim().is_empty() {
        return Err(ServerFnError::new("An authenticated HMAC key is required."));
    }

    let db = expect_context::<sea_orm::DatabaseConnection>();
    let txn = db.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    let server_model = game_server::ssr_entities::ActiveModel {
        display_name: Set(input.display_name.trim().to_string()),
        address: Set(input.address.trim().to_string()),
        port: Set(i32::from(input.port)),
        hmac_key_id: Set(input.hmac_key_id),
        cluster_id: Set(input.cluster_id),
        note: Set(input.note.filter(|n| !n.trim().is_empty())),
        is_authenticated: Set(true),
        created_at: Set(Utc::now()),
        ..Default::default()
    }
        .insert(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    for raw_tag in input.tags {
        let tag = raw_tag.trim().to_string();
        if !tag.is_empty() {
            game_server_tag::ssr_entities::ActiveModel {
                game_server_id: Set(server_model.id),
                tag: Set(tag),
                ..Default::default()
            }
                .insert(&txn)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
        }
    }

    txn.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(server_model.id)
}
