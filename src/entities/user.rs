#[cfg(feature = "ssr")]
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(EnumIter, DeriveActiveEnum))]
#[cfg_attr(feature = "ssr", sea_orm(rs_type = "String", db_type = "String(StringLen::None)"))]
pub enum Role {
    #[cfg_attr(feature = "ssr", sea_orm(string_value = "User"))]
    User,
    #[cfg_attr(feature = "ssr", sea_orm(string_value = "Moderator"))]
    Moderator,
    #[cfg_attr(feature = "ssr", sea_orm(string_value = "Admin"))]
    Admin,
}

impl PartialOrd for Role {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Role {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let rank = |r: &Role| match r {
            Role::User => 1,
            Role::Moderator => 2,
            Role::Admin => 3,
        };
        rank(self).cmp(&rank(other))
    }
}

#[cfg(feature = "ssr")]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(unique)]
    pub email: String,
    pub display_name: String,
    pub password_hash: Option<String>,
    pub discord_id: Option<String>,
    pub x_id: Option<String>,
    pub avatar_url: Option<String>,
    pub role: Role,
    pub session_version: i32,
}

#[cfg(feature = "ssr")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "ssr")]
impl ActiveModelBehavior for ActiveModel {}
