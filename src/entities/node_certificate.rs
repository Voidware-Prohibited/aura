#[cfg(feature = "ssr")]
use sea_orm::entity::prelude::*;

#[cfg(feature = "ssr")]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "node_certificates")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub cert_serial: String,
    #[sea_orm(indexed)]
    pub node_id: String,
    pub node_hostname: String,
    pub issued_by: String,
    pub parent_serial: Option<String>,
    pub issued_at: DateTimeUtc,
    pub expires_at: DateTimeUtc,
    pub revoked_at: Option<DateTimeUtc>,
    pub revoked_reason: Option<String>,
}

#[cfg(feature = "ssr")]
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[cfg(feature = "ssr")]
impl ActiveModelBehavior for ActiveModel {}

#[cfg(feature = "ssr")]
#[derive(sea_orm_migration::prelude::DeriveMigrationName)]
pub struct Migration;

#[cfg(feature = "ssr")]
#[async_trait::async_trait]
impl sea_orm_migration::MigrationTrait for Migration {
    async fn up(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), sea_orm_migration::DbErr> {
        use sea_orm_migration::prelude::{ColumnDef, DeriveIden, Index, Table};

        #[derive(DeriveIden)]
        enum NodeCertificates {
            Table,
            CertSerial,
            NodeId,
            NodeHostname,
            IssuedBy,
            ParentSerial,
            IssuedAt,
            ExpiresAt,
            RevokedAt,
            RevokedReason,
        }

        manager
            .create_table(
                Table::create()
                    .table(NodeCertificates::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(NodeCertificates::CertSerial)
                            .string()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(NodeCertificates::NodeId).string().not_null())
                    .col(
                        ColumnDef::new(NodeCertificates::NodeHostname)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(NodeCertificates::IssuedBy).string().not_null())
                    .col(
                        ColumnDef::new(NodeCertificates::ParentSerial)
                            .string()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(NodeCertificates::IssuedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(NodeCertificates::ExpiresAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(NodeCertificates::RevokedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(NodeCertificates::RevokedReason)
                            .string()
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_node_certificates_node_id")
                    .table(NodeCertificates::Table)
                    .col(NodeCertificates::NodeId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_node_certificates_revoked_at")
                    .table(NodeCertificates::Table)
                    .col(NodeCertificates::RevokedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &sea_orm_migration::SchemaManager) -> Result<(), sea_orm_migration::DbErr> {
        use sea_orm_migration::prelude::{DeriveIden, Table};

        #[derive(DeriveIden)]
        enum NodeCertificates {
            Table,
        }

        manager
            .drop_table(Table::drop().table(NodeCertificates::Table).to_owned())
            .await
    }
}
