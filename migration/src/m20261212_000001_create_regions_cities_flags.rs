use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. Flags table
        manager
            .create_table(
                Table::create()
                    .table(Flags::Table)
                    .if_not_exists()
                    .col(pk_auto(Flags::Id))
                    .col(string_len_uniq(Flags::CountryAlpha2Code, 2))
                    .col(string(Flags::DisplayName))
                    .to_owned(),
            )
            .await?;

        // 2. Cities table
        manager
            .create_table(
                Table::create()
                    .table(Cities::Table)
                    .if_not_exists()
                    .col(pk_auto(Cities::Id))
                    .col(string_len_uniq(Cities::IataCode, 3))
                    .col(string(Cities::DisplayName))
                    .col(string_len(Cities::CountryAlpha2Code, 2))
                    .col(double(Cities::MapX))
                    .col(double(Cities::MapY))
                    .to_owned(),
            )
            .await?;

        // 3. Regions table
        manager
            .create_table(
                Table::create()
                    .table(Regions::Table)
                    .if_not_exists()
                    .col(pk_auto(Regions::Id))
                    .col(string_uniq(Regions::ShortCode))
                    .col(string(Regions::DisplayNameKey))
                    .col(string_null(Regions::FallbackDisplayName))
                    .col(string_null(Regions::Locales))
                    .col(string(Regions::Color))
                    .col(string_null(Regions::PhysicalLocation))
                    .col(string_null(Regions::AdditionalFlags))
                    .col(string_null(Regions::Compliance))
                    .col(text_null(Regions::Notes))
                    .to_owned(),
            )
            .await?;

        // 4. Join table for Region <-> Cities (required multi-select)
        manager
            .create_table(
                Table::create()
                    .table(RegionCities::Table)
                    .if_not_exists()
                    .col(integer(RegionCities::RegionId))
                    .col(integer(RegionCities::CityId))
                    .primary_key(
                        Index::create()
                            .col(RegionCities::RegionId)
                            .col(RegionCities::CityId),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(RegionCities::Table, RegionCities::RegionId)
                            .to(Regions::Table, Regions::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(RegionCities::Table, RegionCities::CityId)
                            .to(Cities::Table, Cities::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // 5. Pre-populate Flags
        let insert_flags = Query::insert()
            .into_table(Flags::Table)
            .columns([Flags::CountryAlpha2Code, Flags::DisplayName])
            .values_panic(["US".into(), "United States".into()])
            .values_panic(["GB".into(), "United Kingdom".into()])
            .values_panic(["DE".into(), "Germany".into()])
            .values_panic(["JP".into(), "Japan".into()])
            .values_panic(["SG".into(), "Singapore".into()])
            .values_panic(["AU".into(), "Australia".into()])
            .to_owned();
        manager.exec_stmt(insert_flags).await?;

        // 6. Pre-populate Cities (with normalized 0..100 or lat/lon map coordinates)
        let insert_cities = Query::insert()
            .into_table(Cities::Table)
            .columns([
                Cities::IataCode,
                Cities::DisplayName,
                Cities::CountryAlpha2Code,
                Cities::MapX,
                Cities::MapY,
            ])
            .values_panic(["SFO".into(), "San Francisco".into(), "US".into(), 16.0.into(), 38.0.into()])
            .values_panic(["IAD".into(), "Ashburn".into(), "US".into(), 28.0.into(), 37.0.into()])
            .values_panic(["LHR".into(), "London".into(), "GB".into(), 49.0.into(), 29.0.into()])
            .values_panic(["FRA".into(), "Frankfurt".into(), "DE".into(), 52.0.into(), 30.0.into()])
            .values_panic(["NRT".into(), "Tokyo".into(), "JP".into(), 88.0.into(), 39.0.into()])
            .values_panic(["SIN".into(), "Singapore".into(), "SG".into(), 79.0.into(), 58.0.into()])
            .values_panic(["SYD".into(), "Sydney".into(), "AU".into(), 91.0.into(), 78.0.into()])
            .to_owned();
        manager.exec_stmt(insert_cities).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(RegionCities::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Regions::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Cities::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Flags::Table).to_owned()).await?;
        Ok(())
    }
}

#[derive(DeriveIden)]
enum Flags {
    Table,
    Id,
    CountryAlpha2Code,
    DisplayName,
}

#[derive(DeriveIden)]
enum Cities {
    Table,
    Id,
    IataCode,
    DisplayName,
    CountryAlpha2Code,
    MapX,
    MapY,
}

#[derive(DeriveIden)]
enum Regions {
    Table,
    Id,
    ShortCode,
    DisplayNameKey,
    FallbackDisplayName,
    Locales,
    Color,
    PhysicalLocation,
    AdditionalFlags,
    Compliance,
    Notes,
}

#[derive(DeriveIden)]
enum RegionCities {
    Table,
    RegionId,
    CityId,
}
