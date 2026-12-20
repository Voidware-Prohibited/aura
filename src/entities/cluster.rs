#[cfg(feature = "ssr")]
pub mod ssr_entities {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "clusters")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub name: String,
        #[sea_orm(unique)]
        pub short_name: String,
        pub avatar_url: Option<String>,
        pub note: Option<String>,
        pub created_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(has_many = "super::super::game_server::ssr_entities::Entity")]
        GameServers,
    }

    impl Related<super::super::game_server::ssr_entities::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::GameServers.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}
