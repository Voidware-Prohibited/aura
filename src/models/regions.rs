use std::collections::HashSet;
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
    pub cities: Vec<crate::entities::regions::CityOption>,
    pub flags: Vec<crate::entities::regions::FlagOption>,
}

pub fn alpha2_to_flag_emoji(code: &str) -> String {
    code.to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .filter_map(|c| char::from_u32(0x1F1E6 + (c as u32 - 'A' as u32)))
        .collect()
}

pub fn resolve_selected_flags(
    selected_city_ids: &[String],
    extra_flag_codes: &[String],
    cities: &[CityOption],
    flags: &[FlagOption],
) -> Vec<FlagOption> {
    let mut seen_codes = HashSet::new();
    let mut resolved = Vec::new();

    for city_id in selected_city_ids {
        if let Some(city) = cities.iter().find(|c| c.id.to_string() == *city_id) {
            let code = city.country_alpha2_code.to_uppercase();
            if seen_codes.insert(code.clone()) {
                if let Some(flag) = flags.iter().find(|f| f.country_alpha2_code.eq_ignore_ascii_case(&code)) {
                    resolved.push(flag.clone());
                }
            }
        }
    }

    for code in extra_flag_codes {
        let normalized = code.to_uppercase();
        if seen_codes.insert(normalized.clone()) {
            if let Some(flag) = flags.iter().find(|f| f.country_alpha2_code.eq_ignore_ascii_case(&normalized)) {
                resolved.push(flag.clone());
            }
        }
    }

    resolved
}
