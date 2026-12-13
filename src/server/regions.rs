use leptos::prelude::*;
use leptos::server;
use crate::entities::regions::{CityOption, CreateRegionInput, FlagOption, RegionEditData, RegionFormOptions, RegionListItem};

#[cfg(feature = "ssr")]
use crate::entities::regions::ssr_entities::{self, flag, region, region_city};

#[server(GetRegionFormOptions, "/api")]
pub async fn get_region_form_options() -> Result<RegionFormOptions, ServerFnError> {
    use sea_orm::{EntityTrait, QueryOrder};
    use ssr_entities::{self, flag};

    let db = expect_context::<sea_orm::DatabaseConnection>();

    let cities = ssr_entities::Entity::find()
        .order_by_asc(ssr_entities::Column::IataCode)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|c| CityOption {
            id: c.id,
            iata_code: c.iata_code,
            display_name: c.display_name,
            country_alpha2_code: c.country_alpha2_code,
            map_x: c.map_x,
            map_y: c.map_y,
        })
        .collect();

    let flags = flag::Entity::find()
        .order_by_asc(flag::Column::DisplayName)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|f| FlagOption {
            id: f.id,
            country_alpha2_code: f.country_alpha2_code,
            display_name: f.display_name,
        })
        .collect();

    Ok(RegionFormOptions { cities, flags })
}

#[server(CreateRegion, "/api")]
pub async fn create_region(
    caller_email: String,
    input: CreateRegionInput,
) -> Result<i32, ServerFnError> {
    use sea_orm::{ActiveModelTrait, Set, TransactionTrait};
    use ssr_entities::{region, region_city};

    if caller_email.trim().is_empty() {
        return Err(ServerFnError::new("Unauthorized"));
    }

    // Validate required fields
    let short_code = input.short_code.trim().to_uppercase();
    if short_code.is_empty() {
        return Err(ServerFnError::new("Region Short Code is required."));
    }
    let display_name_key = input.display_name_key.trim().to_string();
    if display_name_key.is_empty() {
        return Err(ServerFnError::new("Fluent Display Name Key is required."));
    }
    if input.city_ids.is_empty() {
        return Err(ServerFnError::new("At least one City must be selected."));
    }

    let db = expect_context::<sea_orm::DatabaseConnection>();
    let txn = db.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    let new_region = region::ActiveModel {
        short_code: Set(short_code),
        display_name_key: Set(display_name_key),
        fallback_display_name: Set(input.fallback_display_name.filter(|s| !s.trim().is_empty())),
        locales: Set((!input.locales.is_empty()).then(|| input.locales.join(","))),
        color: Set(if input.color.trim().is_empty() { "#2563EB".to_string() } else { input.color }),
        physical_location: Set(input.physical_location.filter(|s| !s.trim().is_empty())),
        additional_flags: Set((!input.additional_flags.is_empty()).then(|| input.additional_flags.join(","))),
        compliance: Set(input.compliance.filter(|s| !s.trim().is_empty())),
        notes: Set(input.notes.filter(|s| !s.trim().is_empty())),
        ..Default::default()
    };

    let inserted = new_region
        .insert(&txn)
        .await
        .map_err(|e| ServerFnError::new(format!("Failed to save region: {e}")))?;

    for city_id in input.city_ids {
        let link = region_city::ActiveModel {
            region_id: Set(inserted.id),
            city_id: Set(city_id),
        };
        link.insert(&txn)
            .await
            .map_err(|e| ServerFnError::new(format!("Failed to link city: {e}")))?;
    }

    txn.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(inserted.id)
}

#[server(GetRegions, "/api")]
pub async fn get_regions() -> Result<Vec<RegionListItem>, ServerFnError> {
    use sea_orm::{EntityTrait, QueryOrder};
    use std::collections::HashMap;
    use crate::entities::regions::ssr_entities::{self, region, region_city};

    let db = expect_context::<sea_orm::DatabaseConnection>();

    let regions = region::Entity::find()
        .order_by_asc(region::Column::ShortCode)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let all_cities: HashMap<i32, CityOption> = ssr_entities::Entity::find()
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|c| {
            (
                c.id,
                CityOption {
                    id: c.id,
                    iata_code: c.iata_code,
                    display_name: c.display_name,
                    country_alpha2_code: c.country_alpha2_code,
                    map_x: c.map_x,
                    map_y: c.map_y,
                },
            )
        })
        .collect();

    let links = region_city::Entity::find()
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut cities_by_region: HashMap<i32, Vec<CityOption>> = HashMap::new();
    for link in links {
        if let Some(city) = all_cities.get(&link.city_id) {
            cities_by_region
                .entry(link.region_id)
                .or_default()
                .push(city.clone());
        }
    }

    let items = regions
        .into_iter()
        .map(|r| {
            let mut cities = cities_by_region.remove(&r.id).unwrap_or_default();
            cities.sort_by(|a, b| a.iata_code.cmp(&b.iata_code));

            let locales = r
                .locales
                .as_deref()
                .map(|s| {
                    s.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();

            let additional_flags = r
                .additional_flags
                .as_deref()
                .map(|s| {
                    s.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();

            RegionListItem {
                id: r.id,
                short_code: r.short_code,
                display_name_key: r.display_name_key,
                fallback_display_name: r.fallback_display_name,
                locales,
                color: r.color,
                cities,
                physical_location: r.physical_location,
                additional_flags,
                compliance: r.compliance,
                notes: r.notes,
            }
        })
        .collect();

    Ok(items)
}

#[server(DeleteRegion, "/api")]
pub async fn delete_region(caller_email: String, region_id: i32) -> Result<(), ServerFnError> {
    use sea_orm::EntityTrait;
    use crate::entities::regions::ssr_entities::region;

    if caller_email.trim().is_empty() {
        return Err(ServerFnError::new("Unauthorized"));
    }

    let db = expect_context::<sea_orm::DatabaseConnection>();

    // Cascade foreign key on region_cities removes linked city rows automatically
    region::Entity::delete_by_id(region_id)
        .exec(&db)
        .await
        .map_err(|e| ServerFnError::new(format!("Failed to delete region: {e}")))?;

    Ok(())
}

#[server(GetRegionById, "/api")]
pub async fn get_region_by_id(region_id: i32) -> Result<RegionEditData, ServerFnError> {
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    use crate::entities::regions::ssr_entities::{region, region_city};

    let db = expect_context::<sea_orm::DatabaseConnection>();

    let model = region::Entity::find_by_id(region_id)
        .one(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Region not found."))?;

    let city_ids: Vec<i32> = region_city::Entity::find()
        .filter(region_city::Column::RegionId.eq(region_id))
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .into_iter()
        .map(|rc| rc.city_id)
        .collect();

    let split_csv = |opt: Option<String>| -> Vec<String> {
        opt.map(|s| s.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
            .unwrap_or_default()
    };

    Ok(RegionEditData {
        id: model.id,
        short_code: model.short_code,
        display_name_key: model.display_name_key,
        fallback_display_name: model.fallback_display_name,
        locales: split_csv(model.locales),
        color: model.color,
        city_ids,
        physical_location: model.physical_location,
        additional_flags: split_csv(model.additional_flags),
        compliance: model.compliance,
        notes: model.notes,
    })
}

#[server(UpdateRegion, "/api")]
pub async fn update_region(
    caller_email: String,
    region_id: i32,
    input: CreateRegionInput,
) -> Result<(), ServerFnError> {
    use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, Set, TransactionTrait};
    use crate::entities::regions::ssr_entities::{region, region_city};

    if caller_email.trim().is_empty() {
        return Err(ServerFnError::new("Unauthorized"));
    }

    let short_code = input.short_code.trim().to_uppercase();
    if short_code.is_empty() {
        return Err(ServerFnError::new("Region Short Code is required."));
    }
    let display_name_key = input.display_name_key.trim().to_string();
    if display_name_key.is_empty() {
        return Err(ServerFnError::new("Display Name Fluent Key is required."));
    }
    if input.city_ids.is_empty() {
        return Err(ServerFnError::new("At least one City must be selected."));
    }

    let db = expect_context::<sea_orm::DatabaseConnection>();
    let txn = db.begin().await.map_err(|e| ServerFnError::new(e.to_string()))?;

    let existing = region::Entity::find_by_id(region_id)
        .one(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Region not found."))?;

    let mut active = existing.into_active_model();
    active.short_code = Set(short_code);
    active.display_name_key = Set(display_name_key);
    active.fallback_display_name = Set(input.fallback_display_name.filter(|s| !s.trim().is_empty()));
    active.locales = Set((!input.locales.is_empty()).then(|| input.locales.join(",")));
    active.color = Set(if input.color.trim().is_empty() { "#2563EB".to_string() } else { input.color });
    active.physical_location = Set(input.physical_location.filter(|s| !s.trim().is_empty()));
    active.additional_flags = Set((!input.additional_flags.is_empty()).then(|| input.additional_flags.join(",")));
    active.compliance = Set(input.compliance.filter(|s| !s.trim().is_empty()));
    active.notes = Set(input.notes.filter(|s| !s.trim().is_empty()));
    active.update(&txn).await.map_err(|e| ServerFnError::new(e.to_string()))?;

    region_city::Entity::delete_many()
        .filter(region_city::Column::RegionId.eq(region_id))
        .exec(&txn)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    for city_id in input.city_ids {
        let link = region_city::ActiveModel {
            region_id: Set(region_id),
            city_id: Set(city_id),
        };
        link.insert(&txn).await.map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    txn.commit().await.map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}
