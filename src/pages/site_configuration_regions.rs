use leptos::prelude::*;
use leptos::{component, view, IntoView};
use leptos::prelude::{expect_context, Effect, Resource, RwSignal, Signal};
use leptos_fluent::tr;
use leptos_router::hooks::use_navigate;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, Caption2, Combobox, ComboboxAppearance, ComboboxBind, ComboboxOption, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Divider, Field, Icon, Input, InputAppearance, Material, SwatchPicker, SwatchPickerItem, Table, TableBody, TableCell, TableHeader, TableHeaderCell, TableRow, Text};
use orbital_base_components::{ButtonAppearance, ComboboxSize};
use serde::{Deserialize, Serialize};
use crate::app::{use_app_bar_section, use_page_title};
use crate::components::flags_bar::FlagsBar;
use crate::components::fluent_key_picker::FluentKeyPicker;
use crate::components::locales_bar::LocalesBar;
use crate::entities::regions::{CreateRegionInput, RegionListItem};
use crate::models::regions::{alpha2_to_flag_emoji, resolve_selected_flags, CityOption, FlagOption};
use crate::server::regions::{get_region_by_id, get_regions, DeleteRegion, UpdateRegion};
use crate::server::site_config::get_site_config;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegionFormOptions {
    pub cities: Vec<CityOption>,
    pub flags: Vec<FlagOption>,
}

#[server(GetRegionFormOptions, "/api")]
pub async fn get_region_form_options() -> Result<RegionFormOptions, ServerFnError> {
    use crate::entities::regions::ssr_entities::{self, flag};
    use sea_orm::{EntityTrait, QueryOrder};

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
    use crate::entities::regions::ssr_entities::{region, region_city};
    use sea_orm::{ActiveModelTrait, Set, TransactionTrait};

    if caller_email.trim().is_empty() {
        return Err(ServerFnError::new("Unauthorized"));
    }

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
    let txn = db
        .begin()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let new_region = region::ActiveModel {
        short_code: Set(short_code),
        display_name_key: Set(display_name_key),
        fallback_display_name: Set(input
            .fallback_display_name
            .filter(|s| !s.trim().is_empty())),
        locales: Set((!input.locales.is_empty()).then(|| input.locales.join(","))),
        color: Set(if input.color.trim().is_empty() {
            "#2563EB".to_string()
        } else {
            input.color
        }),
        physical_location: Set(input.physical_location.filter(|s| !s.trim().is_empty())),
        additional_flags: Set((!input.additional_flags.is_empty())
            .then(|| input.additional_flags.join(","))),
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

    txn.commit()
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(inserted.id)
}

#[component]
fn DeleteRegionModal(
    target: RwSignal<Option<RegionListItem>>,
    on_confirm: Callback<i32>,
) -> AnyView {
    view! {
        <Show when=move || target.get().is_some()>
            {move || {
                target.get().map(|item| {
                    let item_id = item.id;
                    let item_code = item.short_code.clone();
                    let prompt_text = format!(
                        "Are you sure you want to delete region {item_code}? This action cannot be undone."
                    );

                    view! {
                        <Dialog open=true>
                            <DialogSurface>
                                <DialogBody>
                                    <DialogTitle>"Delete Region"</DialogTitle>
                                    <DialogContent>{prompt_text}</DialogContent>
                                    <DialogActions>
                                        <span on:click=move |_| target.set(None)>
                                            <Button appearance=ButtonAppearance::Secondary>
                                                "Cancel"
                                            </Button>
                                        </span>
                                        <span on:click=move |_| on_confirm.run(item_id)>
                                            <Button appearance=ButtonAppearance::Primary>
                                                "Delete"
                                            </Button>
                                        </span>
                                    </DialogActions>
                                </DialogBody>
                            </DialogSurface>
                        </Dialog>
                    }
                })
            }}
        </Show>
    }
        .into_any()
}

#[component]
pub fn SiteConfigurationServerViewRegion(
    region: RwSignal<Option<RegionListItem>>,
    on_edit: Callback<i32>,
    on_delete: Callback<RegionListItem>,
) -> AnyView {
    view! {
        <Show when=move || region.get().is_some()>
            {move || {
                region.get().map(|item| {
                    let region_id = item.id;
                    let item_for_delete = item.clone();
                    let display_name = item
                        .fallback_display_name
                        .clone()
                        .unwrap_or_else(|| item.display_name_key.clone());
                    let badge_style = format!(
                        "display: inline-block; border-radius: 6px; background-color: {}; color: white; padding: 4px 10px; font-weight: 600;",
                        item.color
                    );
                    let locales_text = if item.locales.is_empty() {
                        "-".to_string()
                    } else {
                        item.locales.join(", ")
                    };
                    let flags_text = if item.additional_flags.is_empty() {
                        "-".to_string()
                    } else {
                        item.additional_flags
                            .iter()
                            .map(|code| format!("{} {code}", alpha2_to_flag_emoji(code)))
                            .collect::<Vec<_>>()
                            .join(", ")
                    };

                    // Inside `region.get().map(|item| { ... })`
                    let mut seen_codes = std::collections::HashSet::new();
                    let mut region_flags: Vec<FlagOption> = Vec::new();

                    // 1. Collect country codes from `item.cities` (if `RegionListItem` has `cities: Vec<CityOption>` or similar)
                    for city in &item.cities {
                        let normalized = city.country_alpha2_code.to_uppercase();
                        if seen_codes.insert(normalized.clone()) {
                            region_flags.push(FlagOption {
                                id: region_flags.len() as i32,
                                country_alpha2_code: normalized.clone(),
                                display_name: normalized,
                            });
                        }
                    }

                    // 2. Append any `item.additional_flags` not already covered by cities
                    for code in &item.additional_flags {
                        let normalized = code.to_uppercase();
                        if seen_codes.insert(normalized.clone()) {
                            region_flags.push(FlagOption {
                                id: region_flags.len() as i32,
                                country_alpha2_code: normalized.clone(),
                                display_name: normalized,
                            });
                        }
                    }

                    let flags_signal = Signal::stored(region_flags);
                    let locales_signal = Signal::stored(item.locales.clone());

                    view! {
                        <Dialog open=true>
                            <DialogSurface>
                                <DialogBody>
                                    <DialogTitle>
                                        <div style="display: flex; align-items: center; gap: 10px;">
                                            <span style=badge_style>{item.short_code.clone()}</span>
                                            <span>{display_name}</span>
                                        </div>
                                        <FlagsBar flags=flags_signal links=true labels=true />
                                        <LocalesBar locales=locales_signal />
                                    </DialogTitle>
                                    <DialogContent>
                                        <div style="display: flex; flex-direction: column; gap: 10px; margin-top: 8px;">
                                            <div>
                                                <strong>"Fluent Key: "</strong>
                                                <span>{item.display_name_key.clone()}</span>
                                            </div>
                                            <div>
                                                <strong>"Cities: "</strong>
                                                <span>
                                                    {item
                                                        .cities
                                                        .iter()
                                                        .map(|c| {
                                                            let flag = alpha2_to_flag_emoji(&c.country_alpha2_code);
                                                            format!("{flag} {} ({})", c.display_name, c.iata_code)
                                                        })
                                                        .collect::<Vec<_>>()
                                                        .join(", ")}
                                                </span>
                                            </div>
                                            <div>
                                                <strong>"Physical Location: "</strong>
                                                <span>{item.physical_location.clone().unwrap_or_else(|| "-".to_string())}</span>
                                            </div>
                                            <div>
                                                <strong>"Locales: "</strong>
                                                <span>{locales_text}</span>
                                            </div>
                                            <div>
                                                <strong>"Additional Flags: "</strong>
                                                <span>{flags_text}</span>
                                            </div>
                                            <div>
                                                <strong>"Compliance: "</strong>
                                                <span>{item.compliance.clone().unwrap_or_else(|| "None".to_string())}</span>
                                            </div>
                                            <div>
                                                <strong>"Notes: "</strong>
                                                <span>{item.notes.clone().unwrap_or_else(|| "-".to_string())}</span>
                                            </div>
                                        </div>
                                    </DialogContent>
                                    <DialogActions>
                                        <span on:click=move |_| region.set(None)>
                                            <Button appearance=ButtonAppearance::Secondary>
                                                "Close"
                                            </Button>
                                        </span>
                                        <span on:click=move |_| {
                                            region.set(None);
                                            on_edit.run(region_id);
                                        }>
                                            <Button appearance=ButtonAppearance::Secondary>
                                                "Edit"
                                            </Button>
                                        </span>
                                        <span on:click=move |_| {
                                            region.set(None);
                                            on_delete.run(item_for_delete.clone());
                                        }>
                                            <Button appearance=ButtonAppearance::Primary>
                                                "Delete"
                                            </Button>
                                        </span>
                                    </DialogActions>
                                </DialogBody>
                            </DialogSurface>
                        </Dialog>
                    }
                })
            }}
        </Show>
    }
        .into_any()
}


#[component]
fn RegionTableRow(
    region: RegionListItem,
    on_view: Callback<RegionListItem>,
    on_edit: Callback<i32>,
    on_delete: Callback<RegionListItem>,
) -> AnyView {
    let region_id = region.id;
    let edit_href_code = format!("/config/editregion/{region_id}");
    let edit_href_name = format!("/config/editregion/{region_id}");
    let region_for_view_code = region.clone();
    let region_for_view_name = region.clone();
    let region_for_delete = region.clone();
    let display_name = region
        .fallback_display_name
        .clone()
        .unwrap_or_else(|| region.display_name_key.clone());
    let badge_style = format!(
        "display: inline-block; border-radius: 6px; background-color: {}; color: white; padding: 4px 8px; font-weight: 600; cursor: pointer;",
        region.color
    );

    view! {
        <TableRow>
            <TableCell>
                <span style=badge_style
                    on:click=move |_| on_view.run(region_for_view_code.clone())
                >{region.short_code.clone()}</span>
            </TableCell>
            <TableCell>
                <div style="display: flex; flex-direction: column;">
                    <span
                        style="cursor: pointer; font-weight: 600;"
                        on:click=move |_| on_view.run(region_for_view_name.clone())
                    >
                        {display_name}
                    </span>
                    <Caption2>{region.display_name_key.clone()}</Caption2>
                </div>
            </TableCell>
            <TableCell>
                <div style="display: flex; flex-wrap: wrap; gap: 4px;">
                    {region
                        .cities
                        .into_iter()
                        .map(|c| {
                            let flag = alpha2_to_flag_emoji(&c.country_alpha2_code);
                            view! { <span>{format!("{flag} {}", c.iata_code)}</span> }
                        })
                        .collect_view()}
                </div>
            </TableCell>
            <TableCell>
                {region.physical_location.unwrap_or_else(|| "-".to_string())}
            </TableCell>
            <TableCell>
                {region.compliance.unwrap_or_else(|| "None".to_string())}
            </TableCell>
            <TableCell>
                <div style="display: flex; justify-content: flex-end; gap: 8px;">
                    <span
                        style="cursor: pointer;"
                        on:click=move |_| on_edit.run(region_id)
                    >
                        <Button appearance=ButtonAppearance::Subtle>
                            <Icon icon=icondata::AiEditOutlined />
                        </Button>
                    </span>
                    <span
                        style="cursor: pointer;"
                        on:click=move |_| on_delete.run(region_for_delete.clone())
                    >
                        <Button appearance=ButtonAppearance::Subtle>
                            <Icon icon=icondata::AiDeleteOutlined />
                        </Button>
                    </span>
                </div>
            </TableCell>
        </TableRow>
    }
        .into_any()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegionSortCol {
    ShortCode,
    DisplayName,
    CityCount,
    Location,
    Compliance,
}

#[component]
pub fn SiteConfigurationServersRegions() -> AnyView {
    let auth = expect_context::<AuthContext>();
    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    let navigate = StoredValue::new(use_navigate());

    let caller_email = move || match auth.session().get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let regions_resource = Resource::new(|| (), |_| get_regions());
    let delete_action = ServerAction::<DeleteRegion>::new();

    let search_query = RwSignal::new(String::new());
    let compliance_filter = RwSignal::new(String::new());
    let compliance_selected = RwSignal::new(Vec::<String>::new());
    let sort_col = RwSignal::new(RegionSortCol::ShortCode);
    let sort_asc = RwSignal::new(true);
    let page = RwSignal::new(1usize);
    let page_size = 10usize;
    let region_to_view = RwSignal::new(Option::<RegionListItem>::None);
    let region_to_delete = RwSignal::new(Option::<RegionListItem>::None);

    Effect::new(move |_| {
        if let Some(Ok(())) = delete_action.value().get() {
            region_to_delete.set(None);
            regions_resource.refetch();
        }
    });

    let toggle_sort = move |col: RegionSortCol| {
        if sort_col.get() == col {
            sort_asc.update(|asc| *asc = !*asc);
        } else {
            sort_col.set(col);
            sort_asc.set(true);
        }
    };

    let on_edit = Callback::new(move |id: i32| {
        let path = format!("/config/editregion/{id}");
        navigate.with_value(|nav| nav(&path, Default::default()));
    });

    let on_view_prompt = Callback::new(move |item: RegionListItem| {
        region_to_view.set(Some(item));
    });

    let on_delete_prompt = Callback::new(move |item: RegionListItem| {
        region_to_delete.set(Some(item));
    });

    let on_confirm_delete = Callback::new(move |region_id: i32| {
        delete_action.dispatch(DeleteRegion {
            caller_email: caller_email(),
            region_id,
        });
    });

    view! {
        <div class="content-flex-container" style="display: flex; flex-direction: column; gap: 16px;">
            <Material>
                <div style="padding: 16px; display: flex; flex-direction: column; gap: 16px;">
                    <h3 class="text-lg font-semibold">"Server Regions"</h3>
                    <Divider/>

                    <Text block=true>"A One or Two Line Description of this section and its elements"</Text>

                    <div class="align-self-end" style="display: flex; gap: 16px; margin: 16px 0;">
                        <a href="/config/importregions/" class="link-pseudobutton secondary"><Icon icon=icondata::BiImportRegular class="link-pseudobutton-icon"/>"Import Regions"</a>
                        <a href="/config/addregion/" class="link-pseudobutton secondary"><Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>"Add Region"</a>
                    </div>

                    <div style="display: flex; gap: 12px; align-items: center;">
                        <Input
                            bind=search_query
                            appearance=InputAppearance::with_placeholder("Search code, name, or city...")
                        />
                        <Combobox
                            bind=ComboboxBind::new(compliance_filter, compliance_selected)
                            appearance=ComboboxAppearance {
                                clearable: true,
                                placeholder: "Filter compliance".into(),
                                ..Default::default()
                            }
                        >
                            <ComboboxOption value="GDPR".to_string() text="GDPR" />
                            <ComboboxOption value="SOC2".to_string() text="SOC 2" />
                            <ComboboxOption value="HIPAA".to_string() text="HIPAA" />
                            <ComboboxOption value="ISO27001".to_string() text="ISO 27001" />
                        </Combobox>
                    </div>

                    <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading regions..."</div> }>
                        {move || match regions_resource.get() {
                            Some(Err(e)) => view! {
                                <div class="orbital-alert orbital-alert-error">{e.to_string()}</div>
                            }
                            .into_any(),
                            Some(Ok(all_regions)) => {
                                let q = search_query.get().trim().to_lowercase();
                                let comp = compliance_selected.get().first().cloned().unwrap_or_default();

                                let mut filtered: Vec<RegionListItem> = all_regions
                                    .into_iter()
                                    .filter(|r| {
                                        let matches_q = q.is_empty()
                                            || r.short_code.to_lowercase().contains(&q)
                                            || r.display_name_key.to_lowercase().contains(&q)
                                            || r.fallback_display_name
                                                .as_deref()
                                                .unwrap_or("")
                                                .to_lowercase()
                                                .contains(&q)
                                            || r.cities.iter().any(|c| {
                                                c.iata_code.to_lowercase().contains(&q)
                                                    || c.display_name.to_lowercase().contains(&q)
                                            });
                                        let matches_comp = comp.is_empty()
                                            || r.compliance.as_deref() == Some(comp.as_str());
                                        matches_q && matches_comp
                                    })
                                    .collect();

                                let asc = sort_asc.get();
                                filtered.sort_by(|a, b| {
                                    let ord = match sort_col.get() {
                                        RegionSortCol::ShortCode => a.short_code.cmp(&b.short_code),
                                        RegionSortCol::DisplayName => a.display_name_key.cmp(&b.display_name_key),
                                        RegionSortCol::CityCount => a.cities.len().cmp(&b.cities.len()),
                                        RegionSortCol::Location => a.physical_location.cmp(&b.physical_location),
                                        RegionSortCol::Compliance => a.compliance.cmp(&b.compliance),
                                    };
                                    if asc { ord } else { ord.reverse() }
                                });

                                let total = filtered.len();
                                let total_pages = total.div_ceil(page_size).max(1);
                                let cur_page = page.get().min(total_pages);
                                let page_items: Vec<RegionListItem> = filtered
                                    .into_iter()
                                    .skip((cur_page - 1) * page_size)
                                    .take(page_size)
                                    .collect();

                                view! {
                                    <div>
                                        <Table>
                                            <TableHeader>
                                                <TableRow>
                                                    <TableHeaderCell>
                                                        <span style="cursor: pointer;" on:click=move |_| toggle_sort(RegionSortCol::ShortCode)>"Region"</span>
                                                    </TableHeaderCell>
                                                    <TableHeaderCell>
                                                        <span style="cursor: pointer;" on:click=move |_| toggle_sort(RegionSortCol::DisplayName)>"Display Name"</span>
                                                    </TableHeaderCell>
                                                    <TableHeaderCell>
                                                        <span style="cursor: pointer;" on:click=move |_| toggle_sort(RegionSortCol::CityCount)>"Cities"</span>
                                                    </TableHeaderCell>
                                                    <TableHeaderCell>
                                                        <span style="cursor: pointer;" on:click=move |_| toggle_sort(RegionSortCol::Location)>"Location"</span>
                                                    </TableHeaderCell>
                                                    <TableHeaderCell>
                                                        <span style="cursor: pointer;" on:click=move |_| toggle_sort(RegionSortCol::Compliance)>"Compliance"</span>
                                                    </TableHeaderCell>
                                                    <TableHeaderCell>
                                                        <div style="text-align: right;">"Actions"</div>
                                                    </TableHeaderCell>
                                                </TableRow>
                                            </TableHeader>
                                            <TableBody>
                                                {page_items
                                                    .into_iter()
                                                    .map(|item| {
                                                        view! {
                                                                                                                        <RegionTableRow
                                                                region=item
                                                                on_view=on_view_prompt
                                                                on_edit=on_edit
                                                                on_delete=on_delete_prompt
                                                            />
                                                        }
                                                    })
                                                    .collect_view()}
                                            </TableBody>
                                        </Table>

                                        <div style="display: flex; justify-content: space-between; align-items: center; margin-top: 12px;">
                                            <Caption2>{format!("Page {cur_page} of {total_pages} ({total} total)")}</Caption2>
                                            <div style="display: flex; gap: 8px;">
                                                <span on:click=move |_| page.update(|p| *p = (*p).saturating_sub(1).max(1))>
                                                    <Button appearance=ButtonAppearance::Secondary>"Previous"</Button>
                                                </span>
                                                <span on:click=move |_| page.update(|p| *p = (*p + 1).min(total_pages))>
                                                    <Button appearance=ButtonAppearance::Secondary>"Next"</Button>
                                                </span>
                                            </div>
                                        </div>
                                    </div>

                                    <h3 class="text-lg font-semibold">"Compliance"</h3>
                                    <Divider/>

                                    <Text block=true>"A One or Two Line Description of this section and its elements"</Text>

                                    <div class="align-self-end" style="display: flex; gap: 16px; margin: 16px 0;">
                                        <a href="/config/importregions/" class="link-pseudobutton secondary"><Icon icon=icondata::BiImportRegular class="link-pseudobutton-icon"/>"Import Regions"</a>
                                        <a href="/config/addregion/" class="link-pseudobutton secondary"><Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>"Add Region"</a>
                                    </div>
                                }
                                .into_any()
                            }
                            None => view! { <div /> }.into_any(),
                        }}
                    </Suspense>
                </div>
            </Material>

            <SiteConfigurationServerViewRegion
                region=region_to_view
                on_edit=on_edit
                on_delete=on_delete_prompt
            />

            <DeleteRegionModal
                target=region_to_delete
                on_confirm=on_confirm_delete
            />
        </div>
    }
        .into_any()
}

#[component]
pub fn SiteConfigurationServersAddRegion() -> AnyView {
    // Auth
    let auth = expect_context::<AuthContext>();
    // Localization
    use leptos_fluent::I18n;
    let i18n = expect_context::<I18n>();
    // Session
    let session = auth.session();
    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    // Navigation
    use_page_title(tr!("nav-site-configuration-regions-add-region"));
    use_app_bar_section(tr!("nav-site-configuration-regions"), Some("/config/regions/".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("nav-site-configuration-regions-add-region"));
        use_app_bar_section(tr!("nav-site-configuration-regions"), Some("/config/regions/".to_string()));
    });

    let navigate = StoredValue::new(use_navigate());

    // Resources
    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let options_resource = Resource::new(|| (), |_| get_region_form_options());

    // Form field signals
    let short_code_value = RwSignal::new(String::new());
    let fluent_key_value = RwSignal::new(String::new());
    let fallback_display_name_value = RwSignal::new(String::new());

    let locales_value = RwSignal::new(String::new());
    let locales_selected = RwSignal::new(Vec::<String>::new());

    let color_selected = RwSignal::new("#2563EB".to_string());

    let cities_value = RwSignal::new(String::new());
    let cities_selected = RwSignal::new(Vec::<String>::new());

    let physical_location_value = RwSignal::new(String::new());
    let physical_location_selected = RwSignal::new(Vec::<String>::new());

    let additional_flags_value = RwSignal::new(String::new());
    let additional_flags_selected = RwSignal::new(Vec::<String>::new());

    let compliance_value = RwSignal::new(String::new());
    let compliance_selected = RwSignal::new(Vec::<String>::new());

    let notes_value = RwSignal::new(String::new());
    let validation_error = RwSignal::new(Option::<String>::None);

    let create_action = ServerAction::<CreateRegion>::new();
    let pending = create_action.pending();

    // Redirect after successful database commit
    {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            if let Some(res) = create_action.value().get() {
                match res {
                    Ok(_) => {
                        navigate.with_value(|nav| nav("/config/regions", Default::default()));
                    }
                    Err(e) => {
                        validation_error.set(Some(e.to_string()));
                    }
                }
            }
        });
    }

    use leptos::wasm_bindgen::JsCast;


    let on_save = move || {
        if pending.get() {
            return;
        }

        let short_code = short_code_value.get().trim().to_string();
        let mut display_name_key = fluent_key_value.get().trim().to_string();
        if display_name_key.is_empty() {
            if let Some(doc) = leptos::web_sys::window().and_then(|w| w.document()) {
                if let Ok(Some(input)) = doc.query_selector("[data-fluent-picker] input") {
                    if let Ok(el) = input.dyn_into::<leptos::web_sys::HtmlInputElement>() {
                        display_name_key = el.value().trim().to_string();
                        fluent_key_value.set(display_name_key.clone());
                    }
                }
            }
        }

        let city_ids: Vec<i32> = cities_selected
            .get()
            .iter()
            .filter_map(|id_str| id_str.parse::<i32>().ok())
            .collect();

        if short_code.is_empty() {
            validation_error.set(Some("Region Short Code is required.".to_string()));
            return;
        }
        if display_name_key.is_empty() {
            validation_error.set(Some("Display Name Fluent Key is required.".to_string()));
            return;
        }
        if city_ids.is_empty() {
            validation_error.set(Some("Please select at least one City.".to_string()));
            return;
        }

        validation_error.set(None);

        let input = CreateRegionInput {
            short_code,
            display_name_key,
            fallback_display_name: Some(fallback_display_name_value.get()),
            locales: locales_selected.get(),
            color: color_selected.get(),
            city_ids,
            physical_location: physical_location_selected.get().first().cloned(),
            additional_flags: additional_flags_selected.get(),
            compliance: compliance_selected.get().first().cloned(),
            notes: Some(notes_value.get()),
        };

        create_action.dispatch(CreateRegion {
            caller_email: caller_email(),
            input,
        });
    };

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match (config_resource.get(), options_resource.get()) {
                (Some(Err(e)), _) | (_, Some(Err(e))) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                (Some(Ok(_)), Some(Ok(form_options))) => {
                    Effect::new(move |_| {
                        locales_value.set(locales_selected.get().join(", "));
                    });
                    let cities_for_multi = form_options.cities.clone();
                    let cities_for_phys = form_options.cities.clone();
                    let cities_for_flags = form_options.cities.clone();
                    let flags_list = form_options.flags.clone();
                    let flags_for_bar = form_options.flags.clone();

                    let active_flags = Memo::new(move |_| {
                        resolve_selected_flags(
                            &cities_selected.get(),
                            &additional_flags_selected.get(),
                            &cities_for_flags,
                            &flags_for_bar,
                        )
                    });

                    let locales_focused = RwSignal::new(false);

                    Effect::new(move |_| {
                        let selected_codes = locales_selected.get();
                        if locales_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            locales_value.set(String::new());
                        } else {
                            // Format selected locales as "Name (code)" when blurred
                            let locales_labels: Vec<String> = selected_codes
                                .iter()
                                .filter_map(|code| {
                                    i18n.languages
                                        .iter()
                                        .find(|l| l.id.to_string() == *code)
                                        .map(|l| format!("{} ({})", l.name, l.id))
                                })
                                .collect();

                            locales_value.set(locales_labels.join(", "));
                        }
                    });

                    let cities_focused = RwSignal::new(false);
                    let cities_for_display = form_options.cities.clone();

                    Effect::new(move |_| {
                        let selected_ids = cities_selected.get();
                        if cities_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            cities_value.set(String::new());
                        } else {
                            // Show comma-separated selected labels when the input is blurred
                            let labels: Vec<String> = cities_for_display
                                .iter()
                                .filter(|c| selected_ids.contains(&c.id.to_string()))
                                .map(|c| format!("{} ({})", c.display_name, c.iata_code))
                                .collect();
                            cities_value.set(labels.join(", "));
                        }
                    });


                    let additional_flags_focused = RwSignal::new(false);
                    let additional_flags_for_display = form_options.flags.clone();
                    Effect::new(move |_| {
                        let additional_flags_selected_ids = additional_flags_selected.get();
                        let selected_codes = additional_flags_selected.get();
                        if additional_flags_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            additional_flags_value.set(String::new());
                        } else {
                            // Show comma-separated selected labels when the input is blurred
                            let additional_flags_labels: Vec<String> = additional_flags_for_display
                                .iter()
                                .filter(|f| selected_codes.contains(&f.country_alpha2_code))
                                .map(|f| alpha2_to_flag_emoji(&f.country_alpha2_code))
                                .collect();
                            additional_flags_value.set(additional_flags_labels.join(", "));
                        }
                    });

                    let swatches = [
                        ("#2563EB", "Blue"),
                        ("#DB2777", "Magenta"),
                        ("#059669", "Green"),
                        ("#EA580C", "Orange"),
                    ];

                    let on_swatch_click = move |ev: leptos::ev::MouseEvent| {
                    use leptos::wasm_bindgen::JsCast;
                    let Some(target) = ev.target().and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok()) else {
                        return;
                    };
                    let Ok(Some(btn)) = target.closest("button, [role='radio'], [data-value]") else {
                        return;
                    };

                    // 1. Check data-value / value attribute if present
                    if let Some(val) = btn.get_attribute("data-value").or_else(|| btn.get_attribute("value")) {
                        if !val.trim().is_empty() {
                            color_selected.set(val);
                            return;
                        }
                    }

                    // 2. Otherwise read the swatch's rendered CSS background-color directly
                    if let Some(win) = leptos::web_sys::window() {
                        if let Ok(Some(style)) = win.get_computed_style(&btn) {
                            if let Ok(bg) = style.get_property_value("background-color") {
                                let bg = bg.trim();
                                if !bg.is_empty() && bg != "transparent" && bg != "rgba(0, 0, 0, 0)" {
                                    color_selected.set(bg.to_string());
                                }
                            }
                        }
                    }
                };

                    view! {
                        <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-general")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    {move || validation_error.get().map(|err| view! {
                                        <div class="orbital-alert orbital-alert-error" style="margin-bottom: 16px;">
                                            {err}
                                        </div>
                                    })}

                                    <Text block=true>"Servers can be organized into Clusters"</Text>

                                    <div style="display: flex; gap: 16px; margin-top: 16px; align-items: flex-start;">
                                        <div style="display: inline-flex; width: fit-content; align-items: center; gap: 8px;">
                                            <Field label="Region Short Code" required=true>
                                                <Caption2>"A short identifier code."</Caption2>
                                                <Input bind=short_code_value appearance=InputAppearance::with_placeholder("NA-WEST01") />
                                            </Field>
                                            <Show when=move || !short_code_value.get().trim().is_empty()>
                                                <Icon icon=icondata::AiCheckOutlined />
                                            </Show>
                                        </div>

                                        <FluentKeyPicker
                                            value=fluent_key_value
                                            prefix="region-"
                                            class="flex-grow-1"
                                            required=true
                                        />

                                        <div style="display: inline-flex; flex-grow: 1">
                                            <Field label="Display Name Fallback" class="flex-grow-1">
                                                <Caption2>"Fallback label if translation key is missing."</Caption2>
                                                <Input bind=fallback_display_name_value appearance=InputAppearance::with_placeholder("US West (San Francisco)") />
                                            </Field>
                                        </div>

                                        <div style="display: flex; flex-direction: column; margin: 0 32px; gap: 8px; align-items: center;">
                                            <span
                                                style=move || format!(
                                                    "display: block; border-radius: 8px; background-color: {}; color: white; padding: 8px 10px;",
                                                    color_selected.get()
                                                )
                                                class="tag-large"
                                            >
                                                {move || {
                                                    let code = short_code_value.get();
                                                    if code.trim().is_empty() {
                                                        "NA-WEST01".to_string()
                                                    } else {
                                                        code.to_uppercase()
                                                    }
                                                }}
                                            </span>
                                            <FlagsBar flags=active_flags links=true />
                                            <LocalesBar locales=locales_selected />
                                        </div>
                                    </div>

                                    <div style="display: flex; gap: 16px; margin-top: 16px;">
                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1">
                                            <Field label="Locales" class="flex-grow-1">
                                                <Caption2>"Supported region locales."</Caption2>
                                                <div
                                                    on:focusin=move |_| {
                                                        locales_focused.set(true);
                                                        locales_value.set(String::new());
                                                    }
                                                    on:focusout=move |_| {
                                                        locales_focused.set(false);
                                                    }
                                                    style="display: flex; flex-grow: 1"
                                                >
                                                    <Combobox class="flex-grow-1"
                                                        bind=ComboboxBind::new(locales_value, locales_selected)
                                                        appearance=ComboboxAppearance {
                                                            clearable: true,
                                                            multiselect: Signal::from(true),
                                                            ..Default::default()
                                                        }
                                                    >
                                                        {i18n
                                                            .languages
                                                            .iter()
                                                            .map(|lang| {
                                                                let id = lang.id.to_string();
                                                                let label = format!("{} ({})", lang.name, lang.id);
                                                                view! {
                                                                    <ComboboxOption value=id text=label />
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </Combobox>
                                                </div>
                                            </Field>
                                        </div>

                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1">
                                            <Field label="Color" class="flex-grow-1">
                                                <Caption2>"Badge color for this region."</Caption2>
                                                <div on:click=on_swatch_click>
                                                    <SwatchPicker default_selected_value="#2563EB">
                                                        {swatches.into_iter().map(|(hex, label)| {
                                                            view! { <SwatchPickerItem value=hex color=hex label=label /> }
                                                        }).collect_view()}
                                                    </SwatchPicker>
                                                </div>
                                            </Field>
                                        </div>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Cities" required=true class="flex-grow-1">
                                            <Caption2>"Select one or more cities in this region."</Caption2>
                                            <div
                                                on:focusin=move |_| {
                                                    cities_focused.set(true);
                                                    cities_value.set(String::new());
                                                }
                                                on:focusout=move |_| {
                                                    cities_focused.set(false);
                                                }
                                                style="display: flex"
                                            >
                                                <Combobox class="flex-grow-1"
                                                    bind=ComboboxBind::new(cities_value, cities_selected)
                                                    appearance=ComboboxAppearance {
                                                        clearable: true,
                                                        multiselect: Signal::from(true),
                                                        size: Signal::from(ComboboxSize::Large),
                                                        ..Default::default()
                                                    }
                                                >
                                                    {cities_for_multi.into_iter().map(|city| {
                                                        let flag = alpha2_to_flag_emoji(&city.country_alpha2_code);
                                                        let label = format!(
                                                            "{} {} ({}) [{:.1}, {:.1}]",
                                                            flag,
                                                            city.display_name,
                                                            city.iata_code,
                                                            city.map_x,
                                                            city.map_y
                                                        );
                                                        view! {
                                                            <ComboboxOption value=city.id.to_string() text=label />
                                                        }
                                                    }).collect_view()}
                                                </Combobox>
                                            </div>
                                        </Field>
                                    </div>

                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-advanced")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    <Text>"Servers can be organized into Clusters"</Text>

                                    <div style="display: flex; margin: 16px 0; gap: 16px;">
                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1;">
                                            <Field label="Physical Location" class="flex-grow-1">
                                                <Caption2>"Primary datacenter city."</Caption2>
                                                <Combobox
                                                    bind=ComboboxBind::new(physical_location_value, physical_location_selected)
                                                    appearance=ComboboxAppearance {
                                                        clearable: true,
                                                        ..Default::default()
                                                    }
                                                >
                                                    {cities_for_phys.into_iter().map(|city| {
                                                        let label = format!("{} ({})", city.display_name, city.iata_code);
                                                        view! {
                                                            <ComboboxOption value=city.iata_code text=label />
                                                        }
                                                    }).collect_view()}
                                                </Combobox>
                                            </Field>
                                        </div>

                                        <div style="display: inline-flex; margin: 16px 0; width: fit-content">
                                            <Field label="Additional Flags">
                                                <Caption2>"Extra country/jurisdiction flags."</Caption2>
                                                    <div
                                                    on:focusin=move |_| {
                                                        additional_flags_focused.set(true);
                                                        additional_flags_value.set(String::new());
                                                    }
                                                    on:focusout=move |_| {
                                                        additional_flags_focused.set(false);
                                                    }
                                                    style="display: flex"
                                                    >
                                                        <Combobox
                                                            bind=ComboboxBind::new(additional_flags_value, additional_flags_selected)
                                                            appearance=ComboboxAppearance {
                                                                clearable: true,
                                                                multiselect: Signal::from(true),
                                                                ..Default::default()
                                                            }
                                                        >
                                                            {flags_list.into_iter().map(|flag| {
                                                                let emoji = alpha2_to_flag_emoji(&flag.country_alpha2_code);
                                                                let label = format!(
                                                                    "{} {} ({})",
                                                                    emoji,
                                                                    flag.display_name,
                                                                    flag.country_alpha2_code
                                                                );
                                                                view! {
                                                                    <ComboboxOption value=flag.country_alpha2_code text=label />
                                                                }
                                                            }).collect_view()}
                                                        </Combobox>
                                                </div>
                                            </Field>
                                        </div>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Compliance">
                                            <Caption2>"Applicable data residency or compliance standard."</Caption2>
                                            <Combobox
                                                bind=ComboboxBind::new(compliance_value, compliance_selected)
                                                appearance=ComboboxAppearance {
                                                    clearable: true,
                                                    ..Default::default()
                                                }
                                            >
                                                <ComboboxOption value="GDPR".to_string() text="GDPR (EU)" />
                                                <ComboboxOption value="SOC2".to_string() text="SOC 2 Type II" />
                                                <ComboboxOption value="HIPAA".to_string() text="HIPAA" />
                                                <ComboboxOption value="ISO27001".to_string() text="ISO 27001" />
                                            </Combobox>
                                        </Field>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Notes" class="flex-grow-1">
                                            <Caption2>"Add a short note that other Admins can see."</Caption2>
                                            <Input bind=notes_value appearance=InputAppearance::with_placeholder("Internal admin notes...") />
                                        </Field>
                                    </div>

                                    <div style="display: flex; gap: 16px; margin-top: 16px">
                                        <div
                                            style="display: inline-flex; flex-grow: 1"
                                            on:click=move |_| {
                                            navigate.with_value(|nav| nav("/config/regions", Default::default()));
                                        }
                                        >
                                            <Button appearance=ButtonAppearance::Secondary>
                                                "Cancel"
                                            </Button>
                                        </div>
                                        <div
                                            style="display: inline-flex;"
                                            on:click=move |_| on_save()
                                        >
                                            <Button appearance=ButtonAppearance::Primary>
                                                {move || if pending.get() { "Saving..." } else { "Save" }}
                                            </Button>
                                        </div>
                                    </div>
                                </div>
                            </Material>
                        </div>
                    }.into_any()
                }
                _ => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
        .into_any()
}

#[component]
pub fn SiteConfigurationServersEditRegion() -> AnyView {
    // Auth
    let auth = expect_context::<AuthContext>();
    // Localization
    use leptos_fluent::I18n;
    let i18n = expect_context::<I18n>();
    // Session
    let session = auth.session();
    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    // Navigation
    use_page_title(tr!("nav-site-configuration-regions-edit-region"));
    use_app_bar_section(tr!("nav-site-configuration-regions"), Some("/config/regions/".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("nav-site-configuration-regions-edit-region"));
        use_app_bar_section(tr!("nav-site-configuration-regions"), Some("/config/regions/".to_string()));
    });

    let navigate = StoredValue::new(use_navigate());

    let params = leptos_router::hooks::use_params_map();
    let region_id = move || {
        params.read().get("id").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0)
    };

    // Rssources
    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let options_resource = Resource::new(|| (), |_| get_region_form_options());
    let region_resource = Resource::new(region_id, |id| get_region_by_id(id));

    let initialized = RwSignal::new(false);

    // Form field signals
    let short_code_value = RwSignal::new(String::new());
    let fluent_key_value = RwSignal::new(String::new());
    let fallback_display_name_value = RwSignal::new(String::new());

    let locales_value = RwSignal::new(String::new());
    let locales_selected = RwSignal::new(Vec::<String>::new());

    let color_selected = RwSignal::new("#2563EB".to_string());

    let cities_value = RwSignal::new(String::new());
    let cities_selected = RwSignal::new(Vec::<String>::new());

    let physical_location_value = RwSignal::new(String::new());
    let physical_location_selected = RwSignal::new(Vec::<String>::new());

    let additional_flags_value = RwSignal::new(String::new());
    let additional_flags_selected = RwSignal::new(Vec::<String>::new());

    let compliance_value = RwSignal::new(String::new());
    let compliance_selected = RwSignal::new(Vec::<String>::new());

    let notes_value = RwSignal::new(String::new());

    let validation_error = RwSignal::new(Option::<String>::None);

    let update_action = ServerAction::<UpdateRegion>::new();
    let pending = update_action.pending();

    // Redirect after successful database commit
    {
        let navigate = navigate.clone();
        Effect::new(move |_| {
            if let Some(res) = update_action.value().get() {
                match res {
                    Ok(_) => {
                        navigate.with_value(|nav| nav("/config/regions", Default::default()));
                    }
                    Err(e) => {
                        validation_error.set(Some(e.to_string()));
                    }
                }
            }
        });
    }

    // Hydrate signals once when region_resource resolves
    Effect::new(move |_| {
        if initialized.get() {
            return;
        }
        if let Some(Ok(data)) = region_resource.get() {
            short_code_value.set(data.short_code);
            fluent_key_value.set(data.display_name_key);
            fallback_display_name_value.set(data.fallback_display_name.unwrap_or_default());
            locales_selected.set(data.locales);
            color_selected.set(data.color);
            cities_selected.set(data.city_ids.into_iter().map(|id| id.to_string()).collect());
            if let Some(phys) = data.physical_location {
                physical_location_value.set(phys.clone());
                physical_location_selected.set(vec![phys]);
            }
            additional_flags_selected.set(data.additional_flags);
            if let Some(comp) = data.compliance {
                compliance_value.set(comp.clone());
                compliance_selected.set(vec![comp]);
            }
            notes_value.set(data.notes.unwrap_or_default());
            initialized.set(true);
        }
    });

    Effect::new(move |_| {
        if let Some(res) = update_action.value().get() {
            match res {
                Ok(_) => navigate.with_value(|nav| nav("/config/regions", Default::default())),
                Err(e) => validation_error.set(Some(e.to_string())),
            }
        }
    });

    use leptos::wasm_bindgen::JsCast;


    let on_save = move || {
        if pending.get() {
            return;
        }
        let short_code = short_code_value.get().trim().to_string();
        let display_name_key = fluent_key_value.get().trim().to_string();
        let city_ids: Vec<i32> = cities_selected
            .get()
            .iter()
            .filter_map(|id_str| id_str.parse::<i32>().ok())
            .collect();

        if short_code.is_empty() {
            validation_error.set(Some("Region Short Code is required.".to_string()));
            return;
        }
        if display_name_key.is_empty() {
            validation_error.set(Some("Display Name Fluent Key is required.".to_string()));
            return;
        }
        if city_ids.is_empty() {
            validation_error.set(Some("Please select at least one City.".to_string()));
            return;
        }

        validation_error.set(None);

        update_action.dispatch(UpdateRegion {
            caller_email: caller_email(),
            region_id: region_id(),
            input: CreateRegionInput {
                short_code,
                display_name_key,
                fallback_display_name: Some(fallback_display_name_value.get()),
                locales: locales_selected.get(),
                color: color_selected.get(),
                city_ids,
                physical_location: physical_location_selected.get().first().cloned(),
                additional_flags: additional_flags_selected.get(),
                compliance: compliance_selected.get().first().cloned(),
                notes: Some(notes_value.get()),
            },
        });
    };


    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match (config_resource.get(), options_resource.get()) {
                (Some(Err(e)), _) | (_, Some(Err(e))) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                (Some(Ok(_)), Some(Ok(form_options))) => {
                    Effect::new(move |_| {
                        locales_value.set(locales_selected.get().join(", "));
                    });
                    let cities_for_multi = form_options.cities.clone();
                    let cities_for_phys = form_options.cities.clone();
                    let cities_for_flags = form_options.cities.clone();
                    let flags_list = form_options.flags.clone();
                    let flags_for_bar = form_options.flags.clone();

                    let active_flags = Memo::new(move |_| {
                        resolve_selected_flags(
                            &cities_selected.get(),
                            &additional_flags_selected.get(),
                            &cities_for_flags,
                            &flags_for_bar,
                        )
                    });

                    let locales_focused = RwSignal::new(false);

                    Effect::new(move |_| {
                        let selected_codes = locales_selected.get();
                        if locales_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            locales_value.set(String::new());
                        } else {
                            // Format selected locales as "Name (code)" when blurred
                            let locales_labels: Vec<String> = selected_codes
                                .iter()
                                .filter_map(|code| {
                                    i18n.languages
                                        .iter()
                                        .find(|l| l.id.to_string() == *code)
                                        .map(|l| format!("{} ({})", l.name, l.id))
                                })
                                .collect();

                            locales_value.set(locales_labels.join(", "));
                        }
                    });

                    let cities_focused = RwSignal::new(false);
                    let cities_for_display = form_options.cities.clone();

                    Effect::new(move |_| {
                        let selected_ids = cities_selected.get();
                        if cities_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            cities_value.set(String::new());
                        } else {
                            // Show comma-separated selected labels when the input is blurred
                            let labels: Vec<String> = cities_for_display
                                .iter()
                                .filter(|c| selected_ids.contains(&c.id.to_string()))
                                .map(|c| format!("{} ({})", c.display_name, c.iata_code))
                                .collect();
                            cities_value.set(labels.join(", "));
                        }
                    });

                    let flags_for_display = form_options.flags.clone();
                    Effect::new(move |_| {
                        let selected_codes = additional_flags_selected.get();
                        let labels: Vec<String> = flags_for_display
                            .iter()
                            .filter(|f| selected_codes.contains(&f.country_alpha2_code))
                            .map(|f| format!("{} ({})", f.display_name, f.country_alpha2_code))
                            .collect();
                        additional_flags_value.set(labels.join(", "));
                    });

                    let additional_flags_focused = RwSignal::new(false);
                    let additional_flags_for_display = form_options.flags.clone();
                    Effect::new(move |_| {
                        let additional_flags_selected_ids = additional_flags_selected.get();
                        let selected_codes = additional_flags_selected.get();
                        if additional_flags_focused.get() {
                            // Keep the filter input empty while selecting so all options stay visible
                            additional_flags_value.set(String::new());
                        } else {
                            // Show comma-separated selected labels when the input is blurred
                            let additional_flags_labels: Vec<String> = additional_flags_for_display
                                .iter()
                                .filter(|f| selected_codes.contains(&f.country_alpha2_code))
                                .map(|f| alpha2_to_flag_emoji(&f.country_alpha2_code))
                                .collect();
                            additional_flags_value.set(additional_flags_labels.join(", "));
                        }
                    });

                    let swatches = [
                        ("#2563EB", "Blue"),
                        ("#DB2777", "Magenta"),
                        ("#059669", "Green"),
                        ("#EA580C", "Orange"),
                    ];

                    let on_swatch_click = move |ev: leptos::ev::MouseEvent| {
                    use leptos::wasm_bindgen::JsCast;
                    let Some(target) = ev.target().and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok()) else {
                        return;
                    };
                    let Ok(Some(btn)) = target.closest("button, [role='radio'], [data-value]") else {
                        return;
                    };

                    // 1. Check data-value / value attribute if present
                    if let Some(val) = btn.get_attribute("data-value").or_else(|| btn.get_attribute("value")) {
                        if !val.trim().is_empty() {
                            color_selected.set(val);
                            return;
                        }
                    }

                    // 2. Otherwise read the swatch's rendered CSS background-color directly
                    if let Some(win) = leptos::web_sys::window() {
                        if let Ok(Some(style)) = win.get_computed_style(&btn) {
                            if let Ok(bg) = style.get_property_value("background-color") {
                                let bg = bg.trim();
                                if !bg.is_empty() && bg != "transparent" && bg != "rgba(0, 0, 0, 0)" {
                                    color_selected.set(bg.to_string());
                                }
                            }
                        }
                    }
                };

                    view! {
                        <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-general")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    {move || validation_error.get().map(|err| view! {
                                        <div class="orbital-alert orbital-alert-error" style="margin-bottom: 16px;">
                                            {err}
                                        </div>
                                    })}

                                    <Text block=true>"Servers can be organized into Clusters"</Text>

                                    <div style="display: flex; gap: 16px; margin-top: 16px; align-items: flex-start;">
                                        <div style="display: inline-flex; width: fit-content; align-items: center; gap: 8px;">
                                            <Field label="Region Short Code" required=true>
                                                <Caption2>"A short identifier code."</Caption2>
                                                <Input bind=short_code_value appearance=InputAppearance::with_placeholder("NA-WEST01") />
                                            </Field>
                                            <Show when=move || !short_code_value.get().trim().is_empty()>
                                                <Icon icon=icondata::AiCheckOutlined />
                                            </Show>
                                        </div>

                                        <FluentKeyPicker
                                            value=fluent_key_value
                                            prefix=""
                                            class="flex-grow-1"
                                            required=true
                                        />

                                        <div style="display: inline-flex; flex-grow: 1">
                                            <Field label="Display Name Fallback" class="flex-grow-1">
                                                <Caption2>"Fallback label if translation key is missing."</Caption2>
                                                <Input bind=fallback_display_name_value appearance=InputAppearance::with_placeholder("US West (San Francisco)") />
                                            </Field>
                                        </div>

                                        <div style="display: flex; flex-direction: column; margin: 0 32px; gap: 8px; align-items: center;">
                                            <span
                                                style=move || format!(
                                                    "display: block; border-radius: 8px; background-color: {}; color: white; padding: 8px 10px;",
                                                    color_selected.get()
                                                )
                                                class="tag-large"
                                            >
                                                {move || {
                                                    let code = short_code_value.get();
                                                    if code.trim().is_empty() {
                                                        "NA-WEST01".to_string()
                                                    } else {
                                                        code.to_uppercase()
                                                    }
                                                }}
                                            </span>
                                            <FlagsBar flags=active_flags links=true />
                                            <LocalesBar locales=locales_selected />
                                        </div>
                                    </div>

                                    <div style="display: flex; gap: 16px; margin-top: 16px;">
                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1">
                                            <Field label="Locales" class="flex-grow-1">
                                                <Caption2>"Supported region locales."</Caption2>
                                                <div
                                                    on:focusin=move |_| {
                                                        locales_focused.set(true);
                                                        locales_value.set(String::new());
                                                    }
                                                    on:focusout=move |_| {
                                                        locales_focused.set(false);
                                                    }
                                                    style="display: flex; flex-grow: 1"
                                                >
                                                    <Combobox class="flex-grow-1"
                                                        bind=ComboboxBind::new(locales_value, locales_selected)
                                                        appearance=ComboboxAppearance {
                                                            clearable: true,
                                                            multiselect: Signal::from(true),
                                                            ..Default::default()
                                                        }
                                                    >
                                                        {i18n
                                                                .languages
                                                                .iter()
                                                                .map(|lang| {
                                                                    let id = lang.id.to_string();
                                                                    let label = format!("{} ({})", lang.name, lang.id);
                                                                    view! {
                                                                        <ComboboxOption value=id text=label />
                                                                    }
                                                                })
                                                                .collect_view()}
                                                    </Combobox>
                                                </div>
                                            </Field>
                                        </div>

                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1">
                                            <Field label="Color" class="flex-grow-1">
                                                <Caption2>"Badge color for this region."</Caption2>
                                                <div on:click=on_swatch_click>
                                                    <SwatchPicker default_selected_value="#2563EB">
                                                        {swatches.into_iter().map(|(hex, label)| {
                                                            view! { <SwatchPickerItem value=hex color=hex label=label /> }
                                                        }).collect_view()}
                                                    </SwatchPicker>
                                                </div>
                                            </Field>
                                        </div>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Cities" required=true class="flex-grow-1">
                                            <Caption2>"Select one or more cities in this region."</Caption2>
                                            <div
                                                on:focusin=move |_| {
                                                    cities_focused.set(true);
                                                    cities_value.set(String::new());
                                                }
                                                on:focusout=move |_| {
                                                    cities_focused.set(false);
                                                }
                                                style="display: flex"
                                            >
                                                <Combobox class="flex-grow-1"
                                                    bind=ComboboxBind::new(cities_value, cities_selected)
                                                    appearance=ComboboxAppearance {
                                                        clearable: true,
                                                        multiselect: Signal::from(true),
                                                        size: Signal::from(ComboboxSize::Large),
                                                        ..Default::default()
                                                    }
                                                >
                                                    {cities_for_multi.into_iter().map(|city| {
                                                        let flag = alpha2_to_flag_emoji(&city.country_alpha2_code);
                                                        let label = format!(
                                                            "{} {} ({}) [{:.1}, {:.1}]",
                                                            flag,
                                                            city.display_name,
                                                            city.iata_code,
                                                            city.map_x,
                                                            city.map_y
                                                        );
                                                        view! {
                                                            <ComboboxOption value=city.id.to_string() text=label />
                                                        }
                                                    }).collect_view()}
                                                </Combobox>
                                            </div>
                                        </Field>
                                    </div>

                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-advanced")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    <Text>"Servers can be organized into Clusters"</Text>

                                    <div style="display: flex; margin: 16px 0; gap: 16px;">
                                        <div style="display: inline-flex; margin: 16px 0; flex-grow: 1;">
                                            <Field label="Physical Location" class="flex-grow-1">
                                                <Caption2>"Primary datacenter city."</Caption2>
                                                <Combobox
                                                    bind=ComboboxBind::new(physical_location_value, physical_location_selected)
                                                    appearance=ComboboxAppearance {
                                                        clearable: true,
                                                        ..Default::default()
                                                    }
                                                >
                                                    {cities_for_phys.into_iter().map(|city| {
                                                        let label = format!("{} ({})", city.display_name, city.iata_code);
                                                        view! {
                                                            <ComboboxOption value=city.iata_code text=label />
                                                        }
                                                    }).collect_view()}
                                                </Combobox>
                                            </Field>
                                        </div>

                                        <div style="display: inline-flex; margin: 16px 0; width: fit-content">
                                            <Field label="Additional Flags">
                                                <Caption2>"Extra country/jurisdiction flags."</Caption2>
                                                <div
                                                    on:focusin=move |_| {
                                                        additional_flags_focused.set(true);
                                                        additional_flags_value.set(String::new());
                                                    }
                                                    on:focusout=move |_| {
                                                        additional_flags_focused.set(false);
                                                    }
                                                    style="display: flex"
                                                >
                                                    <Combobox
                                                        bind=ComboboxBind::new(additional_flags_value, additional_flags_selected)
                                                        appearance=ComboboxAppearance {
                                                            clearable: true,
                                                            multiselect: Signal::from(true),
                                                            ..Default::default()
                                                        }
                                                    >
                                                        {flags_list.into_iter().map(|flag| {
                                                            let emoji = alpha2_to_flag_emoji(&flag.country_alpha2_code);
                                                            let label = format!(
                                                                "{} {} ({})",
                                                                emoji,
                                                                flag.display_name,
                                                                flag.country_alpha2_code
                                                            );
                                                            view! {
                                                                <ComboboxOption value=flag.country_alpha2_code text=label />
                                                            }
                                                        }).collect_view()}
                                                    </Combobox>
                                                </div>
                                            </Field>
                                        </div>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Compliance">
                                            <Caption2>"Applicable data residency or compliance standard."</Caption2>
                                            <Combobox
                                                bind=ComboboxBind::new(compliance_value, compliance_selected)
                                                appearance=ComboboxAppearance {
                                                    clearable: true,
                                                    ..Default::default()
                                                }
                                            >
                                                <ComboboxOption value="GDPR".to_string() text="GDPR (EU)" />
                                                <ComboboxOption value="SOC2".to_string() text="SOC 2 Type II" />
                                                <ComboboxOption value="HIPAA".to_string() text="HIPAA" />
                                                <ComboboxOption value="ISO27001".to_string() text="ISO 27001" />
                                            </Combobox>
                                        </Field>
                                    </div>

                                    <div style="margin: 16px 0;">
                                        <Field label="Notes" class="flex-grow-1">
                                            <Caption2>"Add a short note that other Admins can see."</Caption2>
                                            <Input bind=notes_value appearance=InputAppearance::with_placeholder("Internal admin notes...") />
                                        </Field>
                                    </div>

                                    <div style="display: flex; gap: 16px; margin-top: 16px">
                                        <div
                                            style="display: inline-flex; flex-grow: 1"
                                            on:click=move |_| {
                                            navigate.with_value(|nav| nav("/config/regions", Default::default()));
                                        }
                                        >
                                            <Button appearance=ButtonAppearance::Secondary>
                                                "Cancel"
                                            </Button>
                                        </div>
                                        <div
                                            style="display: inline-flex;"
                                            on:click=move |_| on_save()
                                        >
                                            <Button appearance=ButtonAppearance::Primary>
                                                {move || if pending.get() { "Saving..." } else { "Save" }}
                                            </Button>
                                        </div>
                                    </div>
                                </div>
                            </Material>
                        </div>
                    }.into_any()
                }
                _ => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
        .into_any()
}

