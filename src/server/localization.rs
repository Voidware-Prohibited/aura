use std::collections::BTreeMap;

use leptos::prelude::*;

use crate::models::localization::{TranslationRow, UpsertTranslationInput};

#[cfg(feature = "ssr")]
fn hardcoded_ftl_sources() -> Vec<(&'static str, &'static str)> {
    vec![
        ("en-US", include_str!("../../locales/en-US/main.ftl")),
        // Add additional compiled locale .ftl files here, e.g.:
        // ("es-ES", include_str!("../../locales/es-ES/main.ftl")),
    ]
}

#[cfg(feature = "ssr")]
fn parse_ftl_entries(ftl_src: &str) -> Vec<(String, String)> {
    ftl_src
        .lines()
        .filter(|line| {
            !line.is_empty()
                && !line.starts_with('#')
                && !line.starts_with(char::is_whitespace)
                && !line.starts_with('-')
        })
        .filter_map(|line| {
            line.split_once('=')
                .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

#[server(GetLocalizationRows, "/api")]
pub async fn get_localization_rows() -> Result<Vec<TranslationRow>, ServerFnError> {
    use sea_orm::{EntityTrait, QueryOrder};
    use crate::entities::localization;

    let db = expect_context::<sea_orm::DatabaseConnection>();

    let db_rows = localization::Entity::find()
        .order_by_asc(localization::Column::Key)
        .all(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let mut grouped: BTreeMap<String, TranslationRow> = BTreeMap::new();

    for (lang_code, ftl_src) in hardcoded_ftl_sources() {
        for (k, v) in parse_ftl_entries(ftl_src) {
            let entry = grouped.entry(k.clone()).or_insert_with(|| TranslationRow {
                key: k,
                translations: BTreeMap::new(),
                placeholder_languages: Vec::new(),
                is_hardcoded: true,
            });
            entry.translations.insert(lang_code.to_string(), v);
        }
    }

    for row in db_rows {
        let entry = grouped.entry(row.key.clone()).or_insert_with(|| TranslationRow {
            key: row.key,
            translations: BTreeMap::new(),
            placeholder_languages: Vec::new(),
            is_hardcoded: false,
        });
        entry.translations.insert(row.language_code.clone(), row.value);
        if row.is_placeholder && !entry.placeholder_languages.contains(&row.language_code) {
            entry.placeholder_languages.push(row.language_code);
        }
    }

    Ok(grouped.into_values().collect())
}

#[server(UpsertLocalizationKey, "/api")]
pub async fn upsert_localization_key(input: UpsertTranslationInput) -> Result<(), ServerFnError> {
    use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
    use crate::entities::localization;

    let key = input.key.trim().to_string();
    if key.is_empty() {
        return Err(ServerFnError::new("Translation key cannot be empty"));
    }

    let placeholder_val = input
        .values
        .get(&input.placeholder_language)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ServerFnError::new("Default/placeholder language value is required"))?;

    let db = expect_context::<sea_orm::DatabaseConnection>();

    localization::Entity::delete_many()
        .filter(localization::Column::Key.eq(&key))
        .exec(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    for (lang_code, raw_val) in &input.values {
        let trimmed = raw_val.trim();
        let (final_val, is_placeholder) = if trimmed.is_empty() {
            (placeholder_val.clone(), true)
        } else {
            (trimmed.to_string(), false)
        };

        let model = localization::ActiveModel {
            key: Set(key.clone()),
            language_code: Set(lang_code.clone()),
            value: Set(final_val),
            is_placeholder: Set(is_placeholder),
            ..Default::default()
        };
        model
            .insert(&db)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
    }

    Ok(())
}

#[server(DeleteLocalizationKey, "/api")]
pub async fn delete_localization_key(key: String) -> Result<(), ServerFnError> {
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    use crate::entities::localization;

    let db = expect_context::<sea_orm::DatabaseConnection>();
    localization::Entity::delete_many()
        .filter(localization::Column::Key.eq(key))
        .exec(&db)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}
