use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(HeartbeatSchedule::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(HeartbeatSchedule::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(HeartbeatSchedule::Address).string().not_null())
                    .col(ColumnDef::new(HeartbeatSchedule::Endpoint).string().not_null())
                    .col(ColumnDef::new(HeartbeatSchedule::IntervalSecs).big_integer().not_null())
                    .col(ColumnDef::new(HeartbeatSchedule::PayloadJson).text().not_null())
                    .col(ColumnDef::new(HeartbeatSchedule::Enabled).boolean().not_null().default(true))
                    .col(ColumnDef::new(HeartbeatSchedule::NextRunAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(HeartbeatSchedule::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum HeartbeatSchedule {
    Table,
    Id,
    Address,
    Endpoint,
    IntervalSecs,
    PayloadJson,
    Enabled,
    NextRunAt,
}
