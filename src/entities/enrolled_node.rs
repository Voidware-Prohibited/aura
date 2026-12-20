#[cfg(feature = "ssr")]
use sea_orm::entity::prelude::*;
#[cfg(feature = "ssr")]
use sea_orm_migration::prelude::{ColumnDef, DeriveIden, Index, MigrationTrait, SchemaManager, Table};

#[cfg(feature = "ssr")]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "enrolled_nodes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub node_id: String,
    pub display_name: String,
    pub short_code: String,
    pub cluster_id: String,
    pub node_hostname: String,
    pub grpc_endpoint: String,
    pub scope: String,
    pub active_cert_serial: String,
    pub status: String,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[cfg(feature = "ssr")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "ssr")]
impl ActiveModelBehavior for ActiveModel {}

#[cfg(feature = "ssr")]
#[derive(DeriveIden)]
enum EnrolledNodes {
    Table,
    NodeId,
    DisplayName,
    ShortCode,
    ClusterId,
    NodeHostname,
    GrpcEndpoint,
    Scope,
    ActiveCertSerial,
    Status,
    CreatedAt,
    UpdatedAt,
}

#[cfg(feature = "ssr")]
pub struct Migration;

#[cfg(feature = "ssr")]
impl sea_orm_migration::MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261219_000002_create_enrolled_nodes"
    }
}

#[cfg(feature = "ssr")]
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(EnrolledNodes::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(EnrolledNodes::NodeId).string().not_null().primary_key())
                    .col(ColumnDef::new(EnrolledNodes::DisplayName).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::ShortCode).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::ClusterId).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::NodeHostname).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::GrpcEndpoint).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::Scope).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::ActiveCertSerial).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::Status).string().not_null())
                    .col(ColumnDef::new(EnrolledNodes::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(EnrolledNodes::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_enrolled_nodes_cluster_id")
                    .table(EnrolledNodes::Table)
                    .col(EnrolledNodes::ClusterId)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(EnrolledNodes::Table).to_owned())
            .await
    }
}
