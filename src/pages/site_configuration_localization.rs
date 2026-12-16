use std::collections::{BTreeMap, BTreeSet, HashMap};

use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::components::{Badge, BadgeAppearance, BadgeColor, Button, Box, ButtonAppearance, ButtonSize, Card, CardContent, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Divider, Field, Icon, Input, Material, Select, Table, TableBody, TableCell, TableHeader, TableHeaderCell, TableRow, Text, TextTag};
use orbital::primitives::{CellAlign, ColumnType, ColumnWidth, DataRecord, DataTable, DataTableColumnDef, DataTableFeatures, DataTableInitialState, DataTableRowModel, DataTableSource, DataTableToolbarConfig, DataValue, PaginationState, PagingMode};
use std::sync::Arc;
use orbital_base_components::{BorderRadius, SpacingInset, ThemeColor, StrokeWidth};
use crate::app::{use_app_bar_section, use_page_title, LocalizationStore};
use crate::components::system_update_bar::SystemUpdateBar;
use crate::i18n::expect_i18n;
use crate::models::localization::{
    sync_db_translations_cache, TranslationRow, UpsertTranslationInput,
};
use crate::server::localization::{
    delete_localization_key, get_localization_rows, upsert_localization_key,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Key,
    Preview,
    Source,
}

#[component]
pub fn SiteConfigurationLocalization() -> impl IntoView {
    let i18n = expect_i18n();
    let db_version = use_context::<RwSignal<u64>>();

    use_page_title(tr!("nav-site-configuration-localization"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-site-configuration-localization"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    let refresh_tick = RwSignal::new(0u64);
    let store = expect_context::<LocalizationStore>();

    // Filters, sorting, pagination
    let search_query = RwSignal::new(String::new());
    let language_filter = RwSignal::new(String::from("all"));
    let prefix_filter = RwSignal::new(String::from("all"));
    let sort_col = RwSignal::new(SortColumn::Key);
    let sort_asc = RwSignal::new(true);
    let page = RwSignal::new(1usize);
    let page_size = RwSignal::new(15usize);

    // Reset page to 1 whenever search or filters change
    Effect::new(move |_| {
        let _ = search_query.get();
        let _ = language_filter.get();
        let _ = prefix_filter.get();
        page.set(1);
    });

    // Modal states: None = closed, Some(None) = Add, Some(Some(row)) = Edit
    let upsert_modal_row = RwSignal::new(None::<Option<TranslationRow>>);
    let view_modal_row = RwSignal::new(None::<TranslationRow>);
    let delete_modal_row = RwSignal::new(None::<TranslationRow>);

    let upsert_open = RwSignal::new(false);
    Effect::new(move |_| {
        if !upsert_open.get() {
            upsert_modal_row.set(None);
        }
    });

    let view_open = RwSignal::new(false);
    Effect::new(move |_| {
        if !view_open.get() {
            view_modal_row.set(None);
        }
    });

    let delete_open = RwSignal::new(false);
    Effect::new(move |_| {
        if !delete_open.get() {
            delete_modal_row.set(None);
        }
    });

    // Dynamic language input signals built from languages.json5
    let form_key = RwSignal::new(String::new());
    let form_error = RwSignal::new(None::<String>);
    let lang_fields: Vec<(String, String, RwSignal<String>)> = i18n
        .languages
        .iter()
        .map(|lang| {
            (
                lang.id.to_string(),
                lang.name.to_string(),
                RwSignal::new(String::new()),
            )
        })
        .collect();

    let lang_fields_add = lang_fields.clone();
    let open_add_modal = move || {
        form_key.set(String::new());
        for (_, _, sig) in &lang_fields_add {
            sig.set(String::new());
        }
        form_error.set(None);
        upsert_modal_row.set(Some(None));
        upsert_open.set(true);
    };

    let lang_fields_edit = lang_fields.clone();
    let open_edit_modal = Callback::new(move |row: TranslationRow| {
        if row.is_hardcoded {
            return;
        }
        form_key.set(row.key.clone());
        for (id, _, sig) in &lang_fields_edit {
            let val = if row.placeholder_languages.contains(id) {
                String::new()
            } else {
                row.translations.get(id).cloned().unwrap_or_default()
            };
            sig.set(val);
        }
        form_error.set(None);
        view_open.set(false);
        upsert_modal_row.set(Some(Some(row)));
        upsert_open.set(true);
    });

    // Server actions
    let upsert_action = Action::new(move |input: &UpsertTranslationInput| {
        let input = input.clone();
        async move { upsert_localization_key(input).await }
    });

    Effect::new(move |_| {
        if let Some(res) = upsert_action.value().get() {
            match res {
                Ok(()) => {
                    upsert_open.set(false);
                    refresh_tick.update(|t| *t += 1);
                    store.refresh_tick.update(|t| *t += 1);
                }
                Err(e) => form_error.set(Some(e.to_string())),
            }
        }
    });

    let delete_action = Action::new(move |key: &String| {
        let key = key.clone();
        async move { delete_localization_key(key).await }
    });

    Effect::new(move |_| {
        if let Some(Ok(())) = delete_action.value().get() {
            delete_open.set(false);
            view_open.set(false);
            refresh_tick.update(|t| *t += 1);
            store.refresh_tick.update(|t| *t += 1);
        }
    });

    let available_prefixes = Memo::new(move |_| {
        let mut prefixes = BTreeSet::new();
        for r in store.rows.get() {
            if let Some((prefix, _)) = r.key.split_once('-') {
                if !prefix.is_empty() {
                    prefixes.insert(format!("{prefix}-*"));
                }
            }
        }
        prefixes.into_iter().collect::<Vec<_>>()
    });

    let filtered_rows = Memo::new(move |_| {
        let mut list = store.rows.get();

        let q = search_query.get().trim().to_lowercase();
        let lang_f = language_filter.get();
        let pref_f = prefix_filter.get();
        let active_lang = if lang_f == "all" {
            i18n.language.get().id.to_string()
        } else {
            lang_f.clone()
        };

        list.retain(|row| {
            if pref_f != "all" {
                let raw_prefix = pref_f.trim_end_matches('*');
                if !row.key.starts_with(raw_prefix) {
                    return false;
                }
            }
            if lang_f != "all" {
                let has_lang = row
                    .translations
                    .get(&lang_f)
                    .map(|v| !v.is_empty())
                    .unwrap_or(false)
                    && !row.placeholder_languages.contains(&lang_f);
                if !has_lang {
                    return false;
                }
            }
            if !q.is_empty() {
                let key_match = row.key.to_lowercase().contains(&q);
                let val_match = row
                    .translations
                    .values()
                    .any(|v| v.to_lowercase().contains(&q));
                if !key_match && !val_match {
                    return false;
                }
            }
            true
        });

        let col = sort_col.get();
        let asc = sort_asc.get();
        list.sort_by(|a, b| {
            let ord = match col {
                SortColumn::Key => a.key.cmp(&b.key),
                SortColumn::Preview => {
                    let av = a.translations.get(&active_lang).map(String::as_str).unwrap_or("");
                    let bv = b.translations.get(&active_lang).map(String::as_str).unwrap_or("");
                    av.cmp(bv)
                }
                SortColumn::Source => a.is_hardcoded.cmp(&b.is_hardcoded),
            };
            if asc { ord } else { ord.reverse() }
        });

        list
    });

    let total_pages = Memo::new(move |_| {
        let total = filtered_rows.get().len();
        let size = page_size.get().max(1);
        total.div_ceil(size).max(1)
    });

    let paginated_rows = Memo::new(move |_| {
        let rows = filtered_rows.get();
        let size = page_size.get().max(1);
        let current = page.get().min(total_pages.get()).max(1);
        let start = (current - 1) * size;
        rows.into_iter().skip(start).take(size).collect::<Vec<_>>()
    });

    let toggle_sort = move |col: SortColumn| {
        if sort_col.get() == col {
            sort_asc.update(|a| *a = !*a);
        } else {
            sort_col.set(col);
            sort_asc.set(true);
        }
    };

    // Data Table Start

    let rows_by_key = Memo::new(move |_| {
        filtered_rows
            .get()
            .into_iter()
            .map(|row| (row.key.clone(), row))
            .collect::<HashMap<String, _>>()
    });

    let table_rows: RwSignal<Vec<DataTableRowModel>> = RwSignal::new(Vec::new());

    Effect::new(move |_| {
        let active_lang = if language_filter.get() == "all" {
            i18n.language.get().id.to_string()
        } else {
            language_filter.get()
        };

        let models = filtered_rows
            .get()
            .into_iter()
            .map(|row| {
                let preview_text = row
                    .translations
                    .get(&active_lang)
                    .or_else(|| row.translations.get("en-US"))
                    .cloned()
                    .unwrap_or_else(|| "—".to_string());

                let source_label = if row.is_hardcoded { "FTL" } else { "Database" };

                let record = DataRecord::new(
                    row.key.clone(),
                    HashMap::from([
                        ("key".into(), DataValue::Text(row.key.clone())),
                        ("translation".into(), DataValue::Text(preview_text)),
                        ("source".into(), DataValue::Text(source_label.into())),
                        ("actions".into(), DataValue::Text(row.key)),
                    ]),
                );

                DataTableRowModel::new(record)
            })
            .collect::<Vec<_>>();

        table_rows.set(models);
    });

    // Convert rows into typed DataRecords for <DataTable>
    let table_records = Memo::new(move |_| {
        let active_lang = if language_filter.get() == "all" {
            i18n.language.get().id.to_string()
        } else {
            language_filter.get()
        };

        filtered_rows
            .get()
            .into_iter()
            .map(|row| {
                let preview_text = row
                    .translations
                    .get(&active_lang)
                    .or_else(|| row.translations.get("en-US"))
                    .cloned()
                    .unwrap_or_else(|| "—".to_string());

                let source_label = if row.is_hardcoded { "FTL" } else { "Database" };

                DataRecord::new(
                    row.key.clone(),
                    HashMap::from([
                        ("key".into(), DataValue::Text(row.key.clone())),
                        ("translation".into(), DataValue::Text(preview_text)),
                        ("source".into(), DataValue::Text(source_label.into())),
                        ("actions".into(), DataValue::Text(row.key)),
                    ]),
                )
            })
            .collect::<Vec<_>>()
    });

    let columns = vec![
        DataTableColumnDef {
            field: "key".into(),
            header_name: "Key".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(1.0),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let key = record.id.clone();
                let key_for_click = key.clone();
                view! {
                <Button
                    appearance=ButtonAppearance::Transparent
                    size=ButtonSize::Small
                    on_click=Callback::new(move |_| {
                        if let Some(row) = rows_by_key.get_untracked().get(&key_for_click).cloned() {
                            view_modal_row.set(Some(row));
                            view_open.set(true);
                        }
                    })
                >
                    <span class="font-mono underline-offset-2 hover:underline">
                        {key}
                    </span>
                </Button>
            }
                    .into_any()
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "translation".into(),
            header_name: "Translation".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Flex(1.0),
            align: CellAlign::Left,
            ..Default::default()
        },
        DataTableColumnDef {
            field: "source".into(),
            header_name: "Source".into(),
            col_type: ColumnType::Text,
            sortable: true,
            filterable: true,
            width: ColumnWidth::Fixed(120.0),
            align: CellAlign::Left,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let is_ftl = matches!(
                record.get("source"),
                Some(DataValue::Text(s)) if s == "FTL"
            );
                if is_ftl {
                    view! {
                    <Badge appearance=BadgeAppearance::Tint color=BadgeColor::Subtle>
                        "FTL"
                    </Badge>
                }
                        .into_any()
                } else {
                    view! {
                    <Badge appearance=BadgeAppearance::Tint color=BadgeColor::Brand>
                        "Database"
                    </Badge>
                }
                        .into_any()
                }
            })),
            ..Default::default()
        },
        DataTableColumnDef {
            field: "actions".into(),
            header_name: "Actions".into(),
            col_type: ColumnType::Text,
            sortable: false,
            filterable: false,
            width: ColumnWidth::Fixed(104.0),
            align: CellAlign::Right,
            cell_view: Some(Arc::new(move |record: DataRecord| {
                let key = record.id.clone();
                let row_opt = rows_by_key.get_untracked().get(&key).cloned();
                let disabled = row_opt.as_ref().map(|r| r.is_hardcoded).unwrap_or(true);
                let row_for_edit = row_opt.clone();
                let row_for_del = row_opt;

                view! {
                <div class="inline-flex items-center justify-end gap-1">
                    <Button
                        appearance=ButtonAppearance::Subtle
                        size=ButtonSize::Small
                        disabled=disabled
                        attr:aria-label="Edit translation"
                        attr:title=if disabled {
                            "Hardcoded FTL keys cannot be edited"
                        } else {
                            "Edit"
                        }
                        on_click=Callback::new(move |_| {
                            if let Some(row) = row_for_edit.clone() {
                                open_edit_modal.run(row);
                            }
                        })
                    >
                        <Icon icon=icondata::AiEditOutlined />
                    </Button>
                    <Button
                        appearance=ButtonAppearance::Subtle
                        size=ButtonSize::Small
                        disabled=disabled
                        attr:aria-label="Delete translation"
                        attr:title=if disabled {
                            "Hardcoded FTL keys cannot be deleted"
                        } else {
                            "Delete"
                        }
                        on_click=Callback::new(move |_| {
                            if let Some(row) = row_for_del.clone() {
                                delete_modal_row.set(Some(row));
                                delete_open.set(true);
                            }
                        })
                    >
                        <Icon icon=icondata::AiDeleteOutlined />
                    </Button>
                </div>
            }
                    .into_any()
            })),
            ..Default::default()
        },
    ];


    // Data Table End


    let lang_fields_save = lang_fields.clone();
    // 1. Wrap `columns`
    let columns = StoredValue::new(columns);

    // 2. Wrap `open_add_modal` if it is a closure (`Fn()`) rather than a `Callback`
    let open_add_modal = Callback::new(move |_| open_add_modal());

    // 3. Wrap `lang_fields` (`Vec<(String, String, RwSignal<String>)>`) in StoredValue
    //    so <Dialog> / <DialogContent> / <DialogActions> closures only capture a `Copy` handle!
    let lang_fields = StoredValue::new(lang_fields);

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
                {move || match store.resource.get() {
                    Some(Err(e)) => view! {
                        <div class="orbital-alert orbital-alert-error">
                            {e.to_string()}
                        </div>
                    }.into_any(),
                        Some(Ok(_)) => view! {
                            <div class="content-flex-container">
                                <SystemUpdateBar />
                                <Material>
                                    <div style="padding: 16px">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("nav-site-configuration-translations")}
                                        </h3>
                                        <Divider />

                                        <Text tag=TextTag::P block=true>"This is a list of API Tokens keys associated with this site. Remove any keys that you do not recognize."</Text>

                                        <div style="display: flex; margin: 16px 0;">
                                            <div style="display: inline-flex; flex-grow: 1; gap: 16px; justify-content: end;">
                                                <Button icon=icondata::BiImportRegular
                                                    appearance=ButtonAppearance::Secondary
                                                >
                                                    "Import Translations"
                                                </Button>
                                                <Button icon=icondata::AiPlusOutlined
                                                    appearance=ButtonAppearance::Secondary
                                                    on_click=Callback::new(move |_| open_add_modal.run(()))
                                                >
                                                    "Add Translation"
                                                </Button>
                                            </div>
                                        </div>


                                        <DataTable class="width-auto"
                                            columns=columns.get_value()
                                            data_source=DataTableSource::Client(table_rows)
                                            paging=PagingMode::Paged
                                            initial_state=DataTableInitialState {
                                                pagination: Some(PaginationState {
                                                    page: 0,
                                                    page_size: 15,
                                                }),
                                                ..Default::default()
                                            }
                                        />

                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("nav-site-configuration-translations")}
                                        </h3>
                                        <Divider />

                                        <Text tag=TextTag::P block=true>"This is a list of API Tokens keys associated with this site. Remove any keys that you do not recognize."</Text>
                                    </div>
                                </Material>
                            </div>
                    }.into_any(),
                    None => view! { <div /> }.into_any(),
                }}
                </Suspense>


            // 1. Add / Edit Translation Modal
            <Dialog open=upsert_open>
                <DialogSurface>
                    <DialogBody>
                        <DialogTitle>
                            {move || if upsert_modal_row.get().flatten().is_some() {
                                "Edit Translation"
                            } else {
                                "Add Translation"
                            }}
                        </DialogTitle>
                        <DialogContent>
                            <div class="space-y-3">
                                <Field label="Translation Key">
                                    <Input
                                        bind=form_key
                                        attr:disabled=move || {
                                            upsert_modal_row.get().flatten().is_some()
                                        }
                                        attr:placeholder="e.g. title-dashboard"
                                    />
                                </Field>

                                {lang_fields.with_value(|fields| {
                                    fields.iter().map(|(lang_id, lang_name, lang_sig)| {
                                        let is_default = lang_id == "en-US";
                                        let label = if is_default {
                                            format!("{lang_name} ({lang_id}) — Default / Placeholder *")
                                        } else {
                                            format!("{lang_name} ({lang_id}) — Leave blank for placeholder")
                                        };
                                        let sig = *lang_sig;

                                        view! {
                                            <Field label=label>
                                                <Input bind=sig />
                                            </Field>
                                        }
                                    }).collect_view()
                                })}

                                {move || form_error.get().map(|err| view! {
                                    <p class="text-sm text-red-500">{err}</p>
                                })}
                            </div>
                        </DialogContent>
                        <DialogActions>
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| upsert_open.set(false))
                            >
                                "Cancel"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Primary
                                on_click=Callback::new(move |_| {
                                    let values: BTreeMap<String, String> = lang_fields.with_value(|fields| {
                                        fields
                                            .iter()
                                            .map(|(id, _, sig)| (id.clone(), sig.get_untracked()))
                                            .collect()
                                    });
                                    upsert_action.dispatch(UpsertTranslationInput {
                                        key: form_key.get_untracked(),
                                        values,
                                        placeholder_language: "en-US".to_string(),
                                    });
                                })
                            >
                                "Save"
                            </Button>
                        </DialogActions>
                    </DialogBody>
                </DialogSurface>
            </Dialog>

            // 2. View Translation Modal
            <Dialog open=view_open>
                <DialogSurface>
                    <DialogBody>
                        <DialogTitle>
                            {move || view_modal_row.get().map(|r| r.key).unwrap_or_default()}
                        </DialogTitle>
                        <DialogContent>
                            {move || view_modal_row.get().map(|row| {
                                view! {
                                    <div class="space-y-2">
                                        {i18n.languages.iter().map(|lang| {
                                            let id = lang.id.to_string();
                                            let val = row
                                                .translations
                                                .get(&id)
                                                .cloned()
                                                .unwrap_or_else(|| "—".to_string());
                                            let is_ph = row.placeholder_languages.contains(&id);
                                            view! {
                                                <div class="border-b pb-2">
                                                    <div class="text-xs font-semibold">
                                                        {format!("{} ({})", lang.name, lang.id)}
                                                        {if is_ph { " [Placeholder]" } else { "" }}
                                                    </div>
                                                    <div class="text-sm">{val}</div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }
                            })}
                        </DialogContent>
                        <DialogActions>
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| view_open.set(false))
                            >
                                "Close"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Secondary
                                disabled=Signal::derive(move || {
                                    view_modal_row.get().map(|r| r.is_hardcoded).unwrap_or(true)
                                })
                                on_click=Callback::new(move |_| {
                                    if let Some(row) = view_modal_row.get() {
                                        open_edit_modal.run(row);
                                    }
                                })
                            >
                                "Edit"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Primary
                                disabled=Signal::derive(move || {
                                    view_modal_row.get().map(|r| r.is_hardcoded).unwrap_or(true)
                                })
                                on_click=Callback::new(move |_| {
                                    if let Some(row) = view_modal_row.get() {
                                        view_open.set(false);
                                        delete_modal_row.set(Some(row));
                                        delete_open.set(true);
                                    }
                                })
                            >
                                "Delete"
                            </Button>
                        </DialogActions>
                    </DialogBody>
                </DialogSurface>
            </Dialog>

            // 3. Delete Confirmation Modal
            <Dialog open=delete_open>
                <DialogSurface>
                    <DialogBody>
                        <DialogTitle>"Delete Translation"</DialogTitle>
                        <DialogContent>
                            <p>
                                {move || delete_modal_row.get().map(|row| {
                                    format!("Are you sure you want to delete '{}'?", row.key)
                                }).unwrap_or_default()}
                            </p>
                        </DialogContent>
                        <DialogActions>
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new(move |_| delete_open.set(false))
                            >
                                "Cancel"
                            </Button>
                            <Button
                                appearance=ButtonAppearance::Primary
                                on_click=Callback::new(move |_| {
                                    if let Some(row) = delete_modal_row.get() {
                                        delete_action.dispatch(row.key);
                                    }
                                })
                            >
                                "Delete"
                            </Button>
                        </DialogActions>
                    </DialogBody>
                </DialogSurface>
            </Dialog>
    }
}
