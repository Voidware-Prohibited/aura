use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CityOption {
    pub id: i32,
    pub iata_code: String,
    pub display_name: String,
    pub country_alpha2_code: String,
    pub map_x: f64,
    pub map_y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlagOption {
    pub id: i32,
    pub country_alpha2_code: String,
    pub display_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegionFormOptions {
    pub cities: Vec<CityOption>,
    pub flags: Vec<FlagOption>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreateRegionInput {
    pub short_code: String,
    pub display_name_key: String,
    #[serde(default)]
    pub fallback_display_name: Option<String>,
    #[serde(default)]
    pub locales: Vec<String>,
    pub color: String,
    #[serde(default)]
    pub city_ids: Vec<i32>,
    #[serde(default)]
    pub physical_location: Option<String>,
    #[serde(default)]
    pub additional_flags: Vec<String>,
    #[serde(default)]
    pub compliance: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegionListItem {
    pub id: i32,
    pub short_code: String,
    pub display_name_key: String,
    pub fallback_display_name: Option<String>,
    pub locales: Vec<String>,
    pub color: String,
    pub cities: Vec<CityOption>,
    pub physical_location: Option<String>,
    pub additional_flags: Vec<String>,
    pub compliance: Option<String>,
    pub notes: Option<String>,
}

#[cfg(feature = "ssr")]
pub mod ssr_entities {
    use sea_orm::entity::prelude::*;

    // --- city.rs ---
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "cities")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(unique)]
        pub iata_code: String,
        pub display_name: String,
        pub country_alpha2_code: String,
        pub map_x: f64,
        pub map_y: f64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
    impl ActiveModelBehavior for ActiveModel {}

    // --- flag.rs ---
    pub mod flag {
        use sea_orm::entity::prelude::*;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "flags")]
        pub struct Model {
            #[sea_orm(primary_key)]
            pub id: i32,
            #[sea_orm(unique)]
            pub country_alpha2_code: String,
            pub display_name: String,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}
        impl ActiveModelBehavior for ActiveModel {}
    }

    // --- region.rs ---
    pub mod region {
        use sea_orm::entity::prelude::*;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "regions")]
        pub struct Model {
            #[sea_orm(primary_key)]
            pub id: i32,
            #[sea_orm(unique)]
            pub short_code: String,
            pub display_name_key: String,
            pub fallback_display_name: Option<String>,
            pub locales: Option<String>,
            pub color: String,
            pub physical_location: Option<String>,
            pub additional_flags: Option<String>,
            pub compliance: Option<String>,
            pub notes: Option<String>,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}
        impl ActiveModelBehavior for ActiveModel {}
    }

    // --- region_city.rs ---
    pub mod region_city {
        use sea_orm::entity::prelude::*;

        #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
        #[sea_orm(table_name = "region_cities")]
        pub struct Model {
            #[sea_orm(primary_key, auto_increment = false)]
            pub region_id: i32,
            #[sea_orm(primary_key, auto_increment = false)]
            pub city_id: i32,
        }

        #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
        pub enum Relation {}
        impl ActiveModelBehavior for ActiveModel {}
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegionEditData {
    pub id: i32,
    pub short_code: String,
    pub display_name_key: String,
    pub fallback_display_name: Option<String>,
    pub locales: Vec<String>,
    pub color: String,
    pub city_ids: Vec<i32>,
    pub physical_location: Option<String>,
    pub additional_flags: Vec<String>,
    pub compliance: Option<String>,
    pub notes: Option<String>,
}
