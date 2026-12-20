#[cfg(feature = "ssr")]
pub mod ssr_entities {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "game_servers")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub display_name: String,
        pub address: String,
        pub port: i32,
        pub hmac_key_id: String,
        pub cluster_id: Option<i32>,
        pub note: Option<String>,
        pub is_authenticated: bool,
        pub created_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::super::cluster::ssr_entities::Entity",
            from = "Column::ClusterId",
            to = "super::super::cluster::ssr_entities::Column::Id",
            on_delete = "SetNull"
        )]
        Cluster,
        #[sea_orm(has_many = "super::super::game_server_tag::ssr_entities::Entity")]
        Tags,
    }

    impl Related<super::super::cluster::ssr_entities::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Cluster.def()
        }
    }

    impl Related<super::super::game_server_tag::ssr_entities::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Tags.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}
