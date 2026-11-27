use crate::entities::user::Role;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HmacKeyItem {
    pub id: String,
    pub label: String,
    pub public_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SiteConfigDto {
    pub site_name: String,
    pub hmac_keys: Vec<HmacKeyItem>,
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
        })
        .collect();

    Ok(SiteConfigDto {
        site_name,
        hmac_keys: keys,
    })
}

#[server(SaveSiteConfig, "/api")]
pub async fn save_site_config(
    caller_email: String,
    payload: SiteConfigDto,
) -> Result<(), ServerFnError> {
    require_role(&caller_email, Role::Moderator).await?;

    use crate::entities::site_config::{db as settings, hmac_key};
    use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set, TransactionTrait};

    let db = expect_context::<DatabaseConnection>();
    let txn = db.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    // 1. Upsert General -> Site Name
    if let Some(existing) = settings::Entity::find_by_id(1)
        .one(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    {
        let mut active: settings::ActiveModel = existing.into();
        active.site_name = Set(payload.site_name);
        active.update(&txn).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    } else {
        let active = settings::ActiveModel {
            id: Set(1),
            site_name: Set(payload.site_name),
        };
        active.insert(&txn).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    // 2. Replace Secrets -> Public HMAC Keys array
    hmac_key::Entity::delete_many()
        .exec(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    for item in payload.hmac_keys {
        if item.label.trim().is_empty() && item.public_key.trim().is_empty() {
            continue;
        }
        let id = if item.id.is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            item.id
        };
        let active_key = hmac_key::ActiveModel {
            id: Set(id),
            label: Set(item.label.trim().to_string()),
            public_key: Set(item.public_key.trim().to_string()),
        };
        active_key.insert(&txn).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    txn.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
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
