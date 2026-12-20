pub use sea_orm_migration::prelude::*;

mod m20261124_000001_create_site_config;
mod m20261124_000002_create_users;
pub mod m20261207_000001_create_heartbeat_schedules;
pub mod m20261212_000001_create_regions_cities_flags;
pub mod create_fluent_translations;
pub mod create_game_servers_and_clusters;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261124_000001_create_site_config::Migration),
            Box::new(m20261124_000002_create_users::Migration),
            Box::new(m20261212_000001_create_regions_cities_flags::Migration),
            Box::new(create_fluent_translations::Migration),
            Box::new(create_game_servers_and_clusters::Migration),
        ]
    }
}
