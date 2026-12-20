use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. clusters
        manager
            .create_table(
                Table::create()
                    .table(Clusters::Table)
                    .if_not_exists()
                    .col(pk_auto(Clusters::Id))
                    .col(string(Clusters::Name))
                    .col(string_uniq(Clusters::ShortName))
                    .col(string_null(Clusters::AvatarUrl))
                    .col(string_null(Clusters::Note))
                    .col(timestamp_with_time_zone(Clusters::CreatedAt))
                    .to_owned(),
            )
            .await?;

        // 2. game_servers
        manager
            .create_table(
                Table::create()
                    .table(GameServers::Table)
                    .if_not_exists()
                    .col(pk_auto(GameServers::Id))
                    .col(string(GameServers::DisplayName))
                    .col(string(GameServers::Address))
                    .col(integer(GameServers::Port))
                    .col(string(GameServers::HmacKeyId))
                    .col(integer_null(GameServers::ClusterId))
                    .col(string_null(GameServers::Note))
                    .col(boolean(GameServers::IsAuthenticated).default(true))
                    .col(timestamp_with_time_zone(GameServers::CreatedAt))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_game_servers_cluster_id")
                            .from(GameServers::Table, GameServers::ClusterId)
                            .to(Clusters::Table, Clusters::Id)
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Prevent duplicate host:port entries
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_game_servers_address_port")
                    .table(GameServers::Table)
                    .col(GameServers::Address)
                    .col(GameServers::Port)
                    .unique()
                    .to_owned(),
            )
            .await?;

        // 3. game_server_tags
        manager
            .create_table(
                Table::create()
                    .table(GameServerTags::Table)
                    .if_not_exists()
                    .col(pk_auto(GameServerTags::Id))
                    .col(integer(GameServerTags::GameServerId))
                    .col(string(GameServerTags::Tag))
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_game_server_tags_game_server_id")
                            .from(GameServerTags::Table, GameServerTags::GameServerId)
                            .to(GameServers::Table, GameServers::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_game_server_tags_server_id_tag")
                    .table(GameServerTags::Table)
                    .col(GameServerTags::GameServerId)
                    .col(GameServerTags::Tag)
                    .unique()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(GameServerTags::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(GameServers::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Clusters::Table).to_owned())
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum Clusters {
    Table,
    Id,
    Name,
    ShortName,
    AvatarUrl,
    Note,
    CreatedAt,
}

#[derive(DeriveIden)]
enum GameServers {
    Table,
    Id,
    DisplayName,
    Address,
    Port,
    HmacKeyId,
    ClusterId,
    Note,
    IsAuthenticated,
    CreatedAt,
}

#[derive(DeriveIden)]
enum GameServerTags {
    Table,
    Id,
    GameServerId,
    Tag,
}
