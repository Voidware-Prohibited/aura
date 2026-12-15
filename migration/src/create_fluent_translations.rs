use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(FluentTranslations::Table)
                    .if_not_exists()
                    .col(pk_auto(FluentTranslations::Id))
                    .col(string(FluentTranslations::Key))
                    .col(string(FluentTranslations::LanguageCode))
                    .col(string(FluentTranslations::Value))
                    .col(boolean(FluentTranslations::IsPlaceholder).default(false))
                    .to_owned(),
            )
            .await?;

        // Prevent duplicate entries for the same key + language pair
        manager
            .create_index(
                Index::create()
                    .name("idx_fluent_translations_key_lang")
                    .table(FluentTranslations::Table)
                    .col(FluentTranslations::Key)
                    .col(FluentTranslations::LanguageCode)
                    .unique()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(FluentTranslations::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum FluentTranslations {
    Table,
    Id,
    Key,
    LanguageCode,
    Value,
    IsPlaceholder,
}
