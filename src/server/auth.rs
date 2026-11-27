use leptos::prelude::*;
use orbital::AuthenticatedUser;
use rand_core::OsRng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthenticatedUser,
}

#[server(CheckBootstrapStatus, "/api")]
pub async fn check_bootstrap_status() -> Result<bool, ServerFnError> {
    Ok(crate::server::bootstrap::is_bootstrap_pending())
}

/// One-time initial Admin registration using the stdout bootstrap token
#[server(ClaimInitialAdmin, "/api")]
pub async fn claim_initial_admin(
    setup_token: String,
    email: String,
    display_name: String,
    password: String,
) -> Result<LoginResponse, ServerFnError> {
    use crate::entities::user::{self, Role};
    use crate::server::bootstrap::consume_bootstrap_token;
    use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, PaginatorTrait, Set, TransactionTrait};

    let clean_email = email.trim().to_lowercase();
    if clean_email.is_empty() || !clean_email.contains('@') {
        return Err(ServerFnError::new("Please enter a valid email address."));
    }
    if password.len() < 12 {
        return Err(ServerFnError::new("Admin password must be at least 12 characters."));
    }

    let db = expect_context::<DatabaseConnection>();
    let txn = db.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    // Double-check inside a DB transaction that no user exists yet
    let existing_count = user::Entity::find()
        .count(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    if existing_count > 0 || !consume_bootstrap_token(&setup_token) {
        return Err(ServerFnError::new("Invalid or already claimed setup token."));
    }

    let hashed = hash_password_argon2(&password)?;
    let user_id = uuid::Uuid::new_v4().to_string();
    let name = if display_name.trim().is_empty() {
        clean_email.clone()
    } else {
        display_name.trim().to_string()
    };

    let admin_model = user::ActiveModel {
        id: Set(user_id.clone()),
        email: Set(clean_email.clone()),
        display_name: Set(name.clone()),
        password_hash: Set(Some(hashed)),
        discord_id: Set(None),
        x_id: Set(None),
        avatar_url: Set(None),
        role: Set(Role::Admin),
        session_version: Set(1),
    };

    admin_model
        .insert(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    txn.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    let auth_user = AuthenticatedUser {
        user_id,
        display_name: Option::from(name),
        email: Some(clean_email),
        avatar_url: None,
        roles: vec!["Admin".to_string()],
        email_verified: true,
    };

    issue_session_cookie(&auth_user, 1)?;
    Ok(LoginResponse { user: auth_user })
}

#[server(LoginWithPassword, "/api")]
pub async fn login_with_password(
    username_or_email: String,
    password: String,
) -> Result<LoginResponse, ServerFnError> {
    use crate::entities::user;
    use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

    let identifier = username_or_email.trim().to_lowercase();
    if identifier.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email and password are required."));
    }

    let db = expect_context::<DatabaseConnection>();
    let found = user::Entity::find()
        .filter(user::Column::Email.eq(&identifier))
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // Always run Argon2 verification (even on missing user) to prevent timing enumeration
    let dummy_hash = "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHR2YWx1ZQ$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let stored_hash = found
        .as_ref()
        .and_then(|u| u.password_hash.as_deref())
        .unwrap_or(dummy_hash);

    let valid = verify_password_argon2(&password, stored_hash);
    let Some(user_model) = found.filter(|_| valid) else {
        return Err(ServerFnError::new("Invalid email or password."));
    };

    let auth_user = AuthenticatedUser {
        user_id: user_model.id.clone(),
        display_name: Option::from(user_model.display_name.clone()),
        email: Some(user_model.email.clone()),
        avatar_url: user_model.avatar_url.clone(),
        roles: vec![format!("{:?}", user_model.role)],
        email_verified: true,
    };

    issue_session_cookie(&auth_user, user_model.session_version)?;
    Ok(LoginResponse { user: auth_user })
}

#[server(GetCurrentSession, "/api")]
pub async fn get_current_session() -> Result<Option<AuthenticatedUser>, ServerFnError> {
    use crate::entities::user;
    use axum::http::header::COOKIE;
    use leptos_axum::extract;
    use sea_orm::{DatabaseConnection, EntityTrait};

    let headers: axum::http::HeaderMap = extract()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let cookie_header = headers
        .get(COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let Some(token) = extract_cookie(cookie_header, "orbital_session") else {
        return Ok(None);
    };

    let Some((user, token_version)) = verify_session_token(token)? else {
        return Ok(None);
    };

    // Confirm user still exists in DB and `session_version` has not been revoked
    let db = expect_context::<DatabaseConnection>();
    let Some(db_user) = user::Entity::find_by_id(&user.user_id)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
    else {
        return Ok(None);
    };

    if db_user.session_version != token_version {
        return Ok(None);
    }

    Ok(Some(AuthenticatedUser {
        user_id: db_user.id,
        display_name: Option::from(db_user.display_name),
        email: Some(db_user.email),
        avatar_url: db_user.avatar_url,
        roles: vec![format!("{:?}", db_user.role)],
        email_verified: true,
    }))
}

#[cfg(feature = "ssr")]
fn hash_password_argon2(password: &str) -> Result<String, ServerFnError> {
    use argon2::{password_hash::PasswordHasher, Argon2};

    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| ServerFnError::new(e.to_string()))
}

#[cfg(feature = "ssr")]
fn verify_password_argon2(password: &str, hash: &str) -> bool {
    use password_hash::phc::PasswordHash;
    use argon2::{
        password_hash::{PasswordVerifier},
        Argon2,
    };

    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(feature = "ssr")]
pub fn issue_session_cookie(user: &AuthenticatedUser, session_version: i32) -> Result<(), ServerFnError> {
    use axum::http::header::{HeaderValue, SET_COOKIE};
    use leptos_axum::ResponseOptions;

    let token = sign_session_token(user, session_version)?;
    let secure_flag = if std::env::var("COOKIE_SECURE").as_deref() == Ok("true") {
        "; Secure"
    } else {
        ""
    };
    let response = expect_context::<ResponseOptions>();
    response.insert_header(
        SET_COOKIE,
        HeaderValue::from_str(&format!(
            "orbital_session={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000{secure_flag}"
        ))
            .map_err(|e| ServerFnError::new(e.to_string()))?,
    );
    Ok(())
}


/// Clears the persistent session cookie on logout
#[server(LogoutSession, "/api")]
pub async fn logout_session() -> Result<(), ServerFnError> {
    use axum::http::header::{HeaderValue, SET_COOKIE};
    use leptos_axum::ResponseOptions;

    let response = expect_context::<ResponseOptions>();
    response.insert_header(
        SET_COOKIE,
        HeaderValue::from_static("orbital_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0"),
    );
    Ok(())
}

#[cfg(feature = "ssr")]
fn extract_cookie<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split(';').find_map(|part| {
        let (k, v) = part.trim().split_once('=')?;
        if k == name && !v.is_empty() {
            Some(v)
        } else {
            None
        }
    })
}

#[cfg(feature = "ssr")]
#[derive(Serialize, Deserialize)]
struct SessionClaims {
    user: AuthenticatedUser,
    ver: i32,
}

#[cfg(feature = "ssr")]
pub fn sign_session_token(
    user: &AuthenticatedUser,
    session_version: i32,
) -> Result<String, ServerFnError> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let secret =
        std::env::var("SESSION_SECRET").unwrap_or_else(|_| "dev-change-me-secret".into());
    let claims = SessionClaims {
        user: user.clone(),
        ver: session_version,
    };
    let payload_json =
        serde_json::to_vec(&claims).map_err(|e| ServerFnError::new(e.to_string()))?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(&payload_json);

    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    mac.update(payload_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    Ok(format!("{payload_b64}.{sig_b64}"))
}

#[cfg(feature = "ssr")]
fn verify_session_token(
    token: &str,
) -> Result<Option<(AuthenticatedUser, i32)>, ServerFnError> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let Some((payload_b64, sig_b64)) = token.split_once('.') else {
        return Ok(None);
    };

    let secret =
        std::env::var("SESSION_SECRET").unwrap_or_else(|_| "dev-change-me-secret".into());
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    mac.update(payload_b64.as_bytes());

    let Ok(sig_bytes) = URL_SAFE_NO_PAD.decode(sig_b64) else {
        return Ok(None);
    };
    if mac.verify_slice(&sig_bytes).is_err() {
        return Ok(None);
    }

    let Ok(payload_bytes) = URL_SAFE_NO_PAD.decode(payload_b64) else {
        return Ok(None);
    };
    let Ok(claims) = serde_json::from_slice::<SessionClaims>(&payload_bytes) else {
        return Ok(None);
    };
    Ok(Some((claims.user, claims.ver)))
}

