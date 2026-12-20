#[cfg(feature = "ssr")]
pub mod ssr_entities {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "game_server_tags")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub game_server_id: i32,
        pub tag: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::super::game_server::ssr_entities::Entity",
            from = "Column::GameServerId",
            to = "super::super::game_server::ssr_entities::Column::Id",
            on_delete = "Cascade"
        )]
        GameServer,
    }

    impl Related<super::super::game_server::ssr_entities::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::GameServer.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}
