use crate::entities::user::Role;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HmacKeyItem {
    pub id: String,
    pub label: String,
    pub public_key: String,
    pub added_on: String, // e.g., "2026-12-08 23:05 UTC" or ISO-8601
    pub added_by: String, // User ID or username for `/users/{added_by}` links
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SiteConfigDto {
    pub site_name: String,
    pub hmac_keys: Vec<HmacKeyItem>,
}

#[server(AddBackendHmacKey, "/api")]
pub async fn add_backend_hmac_key(
    added_on: String,
    added_by: String,
    label: String,
    public_key: String,
    note: String,
) -> Result<HmacKeyItem, ServerFnError> {
    let label = label.trim().to_string();
    let public_key = public_key.trim().to_string();

    if label.is_empty() {
        return Err(ServerFnError::new("Key label cannot be empty."));
    }
    if public_key.is_empty() {
        return Err(ServerFnError::new("Backend HMAC public key is required."));
    }

    // 1. Insert into your SeaORM / database table here and get the generated ID
    // let new_id = ...;
    let new_id = uuid::Uuid::new_v4().to_string();

    Ok(HmacKeyItem {
        id: new_id,
        label,
        public_key,
        added_on,
        added_by,
        note,
    })
}

#[server(AddHmacKey, "/api")]
pub async fn add_hmac_key(
    caller_email: String,
    added_on: String,
    added_by: String,
    label: String,
    public_key: String,
    note: String,
) -> Result<HmacKeyItem, ServerFnError> {
    require_role(&caller_email, Role::Moderator).await?;

    let trimmed_label = label.trim().to_string();
    let trimmed_key = public_key.trim().to_string();
    let trimmed_note = note.trim().to_string();
    let trimmed_added_by = if added_by.trim().is_empty() {
        caller_email.trim().to_string()
    } else {
        added_by.trim().to_string()
    };

    if trimmed_label.is_empty() {
        return Err(ServerFnError::new("Key label cannot be empty."));
    }
    if trimmed_key.is_empty() {
        return Err(ServerFnError::new("Backend public key cannot be empty."));
    }

    use crate::entities::site_config::hmac_key;
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};

    let db = expect_context::<DatabaseConnection>();
    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now();
    let added_on_display = now.format("%b %d, %Y").to_string();

    let active_key = hmac_key::ActiveModel {
        id: Set(id.clone()),
        label: Set(trimmed_label.clone()),
        public_key: Set(trimmed_key.clone()),
        added_on: Set(now.fixed_offset()),
        added_by: Set(trimmed_added_by.clone()),
        note: Set(trimmed_note.clone()),
    };

    active_key
        .insert(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(HmacKeyItem {
        id,
        label: trimmed_label,
        public_key: trimmed_key,
        added_on: added_on_display,
        added_by: trimmed_added_by,
        note: trimmed_note,
    })
}

#[server(DeleteHmacKey, "/api")]
pub async fn delete_hmac_key(
    caller_email: String,
    key_id: String,
) -> Result<(), ServerFnError> {
    require_role(&caller_email, Role::Moderator).await?;

    use crate::entities::site_config::hmac_key;
    use sea_orm::{DatabaseConnection, EntityTrait};

    let db = expect_context::<DatabaseConnection>();

    hmac_key::Entity::delete_by_id(key_id)
        .exec(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

#[server(GetSiteConfig, "/api")]
pub async fn get_site_config(caller_email: String) -> Result<SiteConfigDto, ServerFnError> {
    require_role(&caller_email, Role::Moderator).await?;

    use crate::entities::site_config::{db as settings, hmac_key};
    use sea_orm::{DatabaseConnection, EntityTrait, QueryOrder};

    let db = expect_context::<DatabaseConnection>();

    let site_name = settings::Entity::find_by_id(1)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .map(|m| m.site_name)
        .unwrap_or_else(|| "My Application".to_string());

    let keys = hmac_key::Entity::find()
        .order_by_asc(hmac_key::Column::Label)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|k| HmacKeyItem {
            id: k.id,
            label: k.label,
            public_key: k.public_key,
            added_on: k.added_on.format("%b %d, %Y").to_string(),
            added_by: k.added_by,
            note: k.note,
        })
        .collect();

    Ok(SiteConfigDto {
        site_name,
        hmac_keys: keys,
    })
}

#[server(GetCurrentUserRole, "/api")]
pub async fn get_current_user_role(email: String) -> Result<Role, ServerFnError> {
    use crate::entities::user;
    use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};

    let db = expect_context::<DatabaseConnection>();

    if let Some(existing) = user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    {
        return Ok(existing.role);
    }

    let new_user = user::ActiveModel {
        id: Set(uuid::Uuid::new_v4().to_string()),
        email: Set(email),
        display_name: Default::default(),
        password_hash: Default::default(),
        discord_id: Set(None),
        x_id: Set(None),
        avatar_url: Default::default(),
        role: Set(Role::User),
        session_version: Default::default(),
    };
    let inserted = new_user
        .insert(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(inserted.role)
}

#[cfg(feature = "ssr")]
pub async fn require_role(email: &str, min_role: Role) -> Result<(), ServerFnError> {
    if email.trim().is_empty() {
        return Err(ServerFnError::new("Unauthorized: Login required"));
    }

    let role = get_current_user_role(email.to_string()).await?;
    if role < min_role {
        return Err(ServerFnError::new("Forbidden: Insufficient role"));
    }

    Ok(())
}
