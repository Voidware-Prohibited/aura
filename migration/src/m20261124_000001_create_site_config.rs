use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(SiteSettings::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(SiteSettings::Id).integer().not_null().primary_key())
                    .col(ColumnDef::new(SiteSettings::SiteName).string().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(HmacKeys::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(HmacKeys::Id).string().not_null().primary_key())
                    .col(ColumnDef::new(HmacKeys::Label).string().not_null())
                    .col(ColumnDef::new(HmacKeys::PublicKey).string().not_null())
                    .col(
                        ColumnDef::new(HmacKeys::AddedOn)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(HmacKeys::AddedBy)
                            .string()
                            .not_null()
                            .default(""),
                    )
                    .col(
                        ColumnDef::new(HmacKeys::Note)
                            .text()
                            .not_null()
                            .default(""),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(HmacKeys::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(SiteSettings::Table).to_owned()).await
    }
}

#[derive(DeriveIden)]
enum SiteSettings {
    Table,
    Id,
    SiteName,
}

#[derive(DeriveIden)]
enum HmacKeys {
    Table,
    Id,
    Label,
    PublicKey,
    AddedOn,
    AddedBy,
    Note,
}
