use crate::entities::user::{self, Role};
use crate::server::auth::sign_session_token;
use crate::server::bootstrap::is_bootstrap_pending;
use axum::{
    extract::{Query, State},
    http::{
        header::{COOKIE, SET_COOKIE},
        HeaderMap, HeaderValue,
    },
    response::{IntoResponse, Redirect},
    routing::get,
    Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use orbital::AuthenticatedUser;
use rand::{Rng};
use rand::distr::Alphanumeric;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

#[derive(Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: String,
    pub state: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct OAuthFlowCookie {
    provider: String,
    state: String,
    code_verifier: String,
}

pub fn oauth_routes<S>(db: DatabaseConnection) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::new()
        .route("/auth/discord", get(discord_login))
        .route("/auth/discord/callback", get(discord_callback))
        .route("/auth/x", get(x_login))
        .route("/auth/x/callback", get(x_callback))
        .with_state(db)
}

async fn discord_login() -> impl IntoResponse {
    let client_id = std::env::var("DISCORD_CLIENT_ID").unwrap_or_default();
    let redirect_uri = std::env::var("DISCORD_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3000/auth/discord/callback".into());

    let state = random_token(32);
    let code_verifier = random_token(64);
    let code_challenge = pkce_s256(&code_verifier);

    let url = format!(
        "https://discord.com/api/oauth2/authorize?client_id={}&redirect_uri={}&response_type=code&scope=identify%20email&state={}&code_challenge={}&code_challenge_method=S256",
        urlencoding::encode(&client_id),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&state),
        urlencoding::encode(&code_challenge),
    );

    let mut headers = HeaderMap::new();
    if let Ok(cookie_val) = build_oauth_state_cookie("discord", &state, &code_verifier) {
        headers.insert(SET_COOKIE, cookie_val);
    }

    (headers, Redirect::temporary(&url))
}

async fn discord_callback(
    State(db): State<DatabaseConnection>,
    req_headers: HeaderMap,
    Query(q): Query<OAuthCallbackQuery>,
) -> impl IntoResponse {
    // Block OAuth login until the initial Admin account has been claimed via stdout token
    if is_bootstrap_pending() {
        return Redirect::temporary("/login?error=admin_setup_required").into_response();
    }

    let Some(flow) = verify_oauth_state_cookie(&req_headers, "discord", q.state.as_deref()) else {
        return Redirect::temporary("/login?error=invalid_oauth_state").into_response();
    };

    let client = reqwest::Client::new();
    let client_id = std::env::var("DISCORD_CLIENT_ID").unwrap_or_default();
    let client_secret = std::env::var("DISCORD_CLIENT_SECRET").unwrap_or_default();
    let redirect_uri = std::env::var("DISCORD_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3000/auth/discord/callback".into());

    let token_res: serde_json::Value = match client
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("grant_type", "authorization_code"),
            ("code", q.code.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", flow.code_verifier.as_str()),
        ])
        .send()
        .await
    {
        Ok(r) => r.json().await.unwrap_or_default(),
        Err(_) => return Redirect::temporary("/login?error=discord_oauth_failed").into_response(),
    };

    let Some(access_token) = token_res["access_token"].as_str() else {
        return Redirect::temporary("/login?error=discord_token_failed").into_response();
    };

    let profile: serde_json::Value = match client
        .get("https://discord.com/api/users/@me")
        .bearer_auth(access_token)
        .send()
        .await
    {
        Ok(r) => r.json().await.unwrap_or_default(),
        Err(_) => return Redirect::temporary("/login?error=discord_profile_failed").into_response(),
    };

    let discord_id = profile["id"].as_str().unwrap_or_default().trim().to_string();
    if discord_id.is_empty() {
        return Redirect::temporary("/login?error=discord_missing_id").into_response();
    }

    let username = profile["global_name"]
        .as_str()
        .or_else(|| profile["username"].as_str())
        .unwrap_or("Discord User")
        .to_string();

    let verified_email = if profile["verified"].as_bool().unwrap_or(false) {
        profile["email"].as_str().map(|e| e.trim().to_lowercase())
    } else {
        None
    };

    let avatar_url = profile["avatar"]
        .as_str()
        .map(|hash| format!("https://cdn.discordapp.com/avatars/{discord_id}/{hash}.png"));

    match upsert_oauth_user(
        &db,
        OAuthProvider::Discord(&discord_id),
        verified_email,
        username,
        avatar_url,
    )
        .await
    {
        Ok((auth_user, session_version)) => set_cookie_and_redirect(auth_user, session_version),
        Err(_) => Redirect::temporary("/login?error=oauth_db_failed").into_response(),
    }
}

async fn x_login() -> impl IntoResponse {
    let client_id = std::env::var("X_CLIENT_ID").unwrap_or_default();
    let redirect_uri = std::env::var("X_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3000/auth/x/callback".into());

    let state = random_token(32);
    let code_verifier = random_token(64);
    let code_challenge = pkce_s256(&code_verifier);

    let url = format!(
        "https://x.com/i/oauth2/authorize?response_type=code&client_id={}&redirect_uri={}&scope=users.read%20tweet.read&state={}&code_challenge={}&code_challenge_method=S256",
        urlencoding::encode(&client_id),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(&state),
        urlencoding::encode(&code_challenge),
    );

    let mut headers = HeaderMap::new();
    if let Ok(cookie_val) = build_oauth_state_cookie("x", &state, &code_verifier) {
        headers.insert(SET_COOKIE, cookie_val);
    }

    (headers, Redirect::temporary(&url))
}

async fn x_callback(
    State(db): State<DatabaseConnection>,
    req_headers: HeaderMap,
    Query(q): Query<OAuthCallbackQuery>,
) -> impl IntoResponse {
    // Block OAuth login until the initial Admin account has been claimed via stdout token
    if is_bootstrap_pending() {
        return Redirect::temporary("/login?error=admin_setup_required").into_response();
    }

    let Some(flow) = verify_oauth_state_cookie(&req_headers, "x", q.state.as_deref()) else {
        return Redirect::temporary("/login?error=invalid_oauth_state").into_response();
    };

    let client = reqwest::Client::new();
    let client_id = std::env::var("X_CLIENT_ID").unwrap_or_default();
    let client_secret = std::env::var("X_CLIENT_SECRET").unwrap_or_default();
    let redirect_uri = std::env::var("X_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3000/auth/x/callback".into());

    let token_res: serde_json::Value = match client
        .post("https://api.x.com/2/oauth2/token")
        .basic_auth(&client_id, Some(&client_secret))
        .form(&[
            ("code", q.code.as_str()),
            ("grant_type", "authorization_code"),
            ("client_id", client_id.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("code_verifier", flow.code_verifier.as_str()),
        ])
        .send()
        .await
    {
        Ok(r) => r.json().await.unwrap_or_default(),
        Err(_) => return Redirect::temporary("/login?error=x_oauth_failed").into_response(),
    };

    let Some(access_token) = token_res["access_token"].as_str() else {
        return Redirect::temporary("/login?error=x_token_failed").into_response();
    };

    let profile: serde_json::Value = match client
        .get("https://api.x.com/2/users/me?user.fields=profile_image_url")
        .bearer_auth(access_token)
        .send()
        .await
    {
        Ok(r) => r.json().await.unwrap_or_default(),
        Err(_) => return Redirect::temporary("/login?error=x_profile_failed").into_response(),
    };

    let x_id = profile["data"]["id"].as_str().unwrap_or_default().trim().to_string();
    if x_id.is_empty() {
        return Redirect::temporary("/login?error=x_missing_id").into_response();
    }

    let username = profile["data"]["username"]
        .as_str()
        .unwrap_or("X User")
        .to_string();
    let avatar_url = profile["data"]["profile_image_url"]
        .as_str()
        .map(String::from);

    match upsert_oauth_user(
        &db,
        OAuthProvider::X(&x_id),
        None,
        username,
        avatar_url,
    )
        .await
    {
        Ok((auth_user, session_version)) => set_cookie_and_redirect(auth_user, session_version),
        Err(_) => Redirect::temporary("/login?error=oauth_db_failed").into_response(),
    }
}

enum OAuthProvider<'a> {
    Discord(&'a str),
    X(&'a str),
}

async fn upsert_oauth_user(
    db: &DatabaseConnection,
    provider: OAuthProvider<'_>,
    verified_email: Option<String>,
    display_name: String,
    avatar_url: Option<String>,
) -> Result<(AuthenticatedUser, i32), sea_orm::DbErr> {
    // 1. Check if a user is already linked to this provider ID
    let existing_by_provider = match provider {
        OAuthProvider::Discord(id) => {
            user::Entity::find()
                .filter(user::Column::DiscordId.eq(id))
                .one(db)
                .await?
        }
        OAuthProvider::X(id) => {
            user::Entity::find()
                .filter(user::Column::XId.eq(id))
                .one(db)
                .await?
        }
    };

    // 2. Otherwise, if provider returned a verified email, link to an existing user with that email
    let existing = match existing_by_provider {
        Some(u) => Some(u),
        None => match verified_email.as_deref() {
            Some(email) => {
                user::Entity::find()
                    .filter(user::Column::Email.eq(email))
                    .one(db)
                    .await?
            }
            None => None,
        },
    };

    let saved = if let Some(model) = existing {
        let mut active: user::ActiveModel = model.into();
        if let Some(avatar) = avatar_url {
            active.avatar_url = Set(Some(avatar));
        }
        match provider {
            OAuthProvider::Discord(id) => active.discord_id = Set(Some(id.to_string())),
            OAuthProvider::X(id) => active.x_id = Set(Some(id.to_string())),
        }
        active.update(db).await?
    } else {
        // Always provision new OAuth sign-ups as Role::User (never Admin)
        let fallback_email = match provider {
            OAuthProvider::Discord(id) => format!("discord_{id}@oauth.local"),
            OAuthProvider::X(id) => format!("x_{id}@oauth.local"),
        };
        let email = verified_email.unwrap_or(fallback_email);

        let new_user = user::ActiveModel {
            id: Set(uuid::Uuid::new_v4().to_string()),
            email: Set(email),
            display_name: Set(display_name),
            password_hash: Set(None),
            discord_id: Set(match provider {
                OAuthProvider::Discord(id) => Some(id.to_string()),
                _ => None,
            }),
            x_id: Set(match provider {
                OAuthProvider::X(id) => Some(id.to_string()),
                _ => None,
            }),
            avatar_url: Set(avatar_url),
            role: Set(Role::User),
            session_version: Set(1),
        };
        new_user.insert(db).await?
    };

    let auth_user = AuthenticatedUser {
        user_id: saved.id,
        display_name: Option::from(saved.display_name),
        email: Some(saved.email),
        avatar_url: saved.avatar_url,
        roles: vec![format!("{:?}", saved.role)],
        email_verified: true,
    };

    Ok((auth_user, saved.session_version))
}

fn random_token(len: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

fn pkce_s256(code_verifier: &str) -> String {
    let digest = Sha256::digest(code_verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

fn build_oauth_state_cookie(
    provider: &str,
    state: &str,
    code_verifier: &str,
) -> Result<HeaderValue, ()> {
    let flow = OAuthFlowCookie {
        provider: provider.to_string(),
        state: state.to_string(),
        code_verifier: code_verifier.to_string(),
    };
    let payload_json = serde_json::to_vec(&flow).map_err(|_| ())?;
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);

    let secret = std::env::var("SESSION_SECRET").unwrap_or_else(|_| "dev-change-me-secret".into());
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| ())?;
    mac.update(payload_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    let secure_flag = if std::env::var("COOKIE_SECURE").as_deref() == Ok("true") {
        "; Secure"
    } else {
        ""
    };

    HeaderValue::from_str(&format!(
        "orbital_oauth={payload_b64}.{sig_b64}; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=600{secure_flag}"
    ))
        .map_err(|_| ())
}

fn verify_oauth_state_cookie(
    headers: &HeaderMap,
    expected_provider: &str,
    returned_state: Option<&str>,
) -> Option<OAuthFlowCookie> {
    let returned_state = returned_state?;
    let cookie_header = headers.get(COOKIE)?.to_str().ok()?;
    let raw = cookie_header.split(';').find_map(|part| {
        let (k, v) = part.trim().split_once('=')?;
        if k == "orbital_oauth" && !v.is_empty() {
            Some(v)
        } else {
            None
        }
    })?;

    let (payload_b64, sig_b64) = raw.split_once('.')?;
    let secret = std::env::var("SESSION_SECRET").unwrap_or_else(|_| "dev-change-me-secret".into());
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(payload_b64.as_bytes());

    let sig_bytes = URL_SAFE_NO_PAD.decode(sig_b64).ok()?;
    mac.verify_slice(&sig_bytes).ok()?;

    let payload_bytes = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    let flow: OAuthFlowCookie = serde_json::from_slice(&payload_bytes).ok()?;

    if flow.provider != expected_provider {
        return None;
    }

    let state_matches: bool = flow
        .state
        .as_bytes()
        .ct_eq(returned_state.as_bytes())
        .into();

    if state_matches {
        Some(flow)
    } else {
        None
    }
}

fn set_cookie_and_redirect(
    user: AuthenticatedUser,
    session_version: i32,
) -> axum::response::Response {
    let Ok(token) = sign_session_token(&user, session_version) else {
        return Redirect::temporary("/login?error=session_sign_failed").into_response();
    };

    let secure_flag = if std::env::var("COOKIE_SECURE").as_deref() == Ok("true") {
        "; Secure"
    } else {
        ""
    };

    let mut headers = HeaderMap::new();
    // Issue the 30-day session cookie
    if let Ok(session_val) = HeaderValue::from_str(&format!(
        "orbital_session={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=2592000{secure_flag}"
    )) {
        headers.append(SET_COOKIE, session_val);
    }
    // Clear the single-use OAuth state cookie immediately
    if let Ok(clear_oauth) = HeaderValue::from_str(&format!(
        "orbital_oauth=; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=0{secure_flag}"
    )) {
        headers.append(SET_COOKIE, clear_oauth);
    }

    (headers, Redirect::temporary("/dashboard")).into_response()
}
