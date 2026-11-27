use rand::{Rng};
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait};
use std::sync::Mutex;
use once_cell::sync::OnceCell;
use rand::distr::Alphanumeric;
use subtle::ConstantTimeEq;

static BOOTSTRAP_TOKEN: OnceCell<Mutex<Option<String>>> = OnceCell::new();

pub async fn init_admin_bootstrap(db: &DatabaseConnection) {
    let count = crate::entities::user::Entity::find()
        .count(db)
        .await
        .unwrap_or(1);

    if count == 0 {
        let token: String = rand::rng()
            .sample_iter(&Alphanumeric)
            .take(48)
            .map(char::from)
            .collect();

        log::warn!("============================================================");
        log::warn!("FIRST-TIME SETUP: No admin exists yet.");
        log::warn!("Claim the Admin account at /login using Setup Token:");
        log::warn!("  {token}");
        log::warn!("============================================================");

        let _ = BOOTSTRAP_TOKEN.set(Mutex::new(Some(token)));
    } else {
        let _ = BOOTSTRAP_TOKEN.set(Mutex::new(None));
    }
}

pub fn is_bootstrap_pending() -> bool {
    BOOTSTRAP_TOKEN
        .get()
        .and_then(|m| m.lock().ok())
        .map(|g| g.is_some())
        .unwrap_or(false)
}

/// Constant-time verification that consumes the token on success so it can never be reused
pub fn consume_bootstrap_token(candidate: &str) -> bool {
    let Some(lock) = BOOTSTRAP_TOKEN.get() else {
        return false;
    };
    let Ok(mut guard) = lock.lock() else {
        return false;
    };
    let Some(expected) = guard.as_ref() else {
        return false;
    };

    let matches: bool = expected.as_bytes().ct_eq(candidate.trim().as_bytes()).into();
    if matches {
        *guard = None; // Destroy token immediately
        true
    } else {
        false
    }
}
