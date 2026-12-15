use leptos::prelude::*;
use leptos_fluent::I18n;
use orbital::components::{Badge, BadgeAppearance, Caption1, Caption2, Card, CardContent, CardHeader, Combobox, ComboboxAppearance, ComboboxBind, ComboboxOption, Field, Flex, FlexAlign, FlexGap, Stack, StackConfig, Text};

/// Replace with your keys or `include!(concat!(env!("OUT_DIR"), "/fluent_keys.rs"));`
const FLUENT_KEYS: &[&str] = &[
    "auth-login-title",
    "auth-login-submit",
    "auth-logout-confirm",
    "settings-theme-label",
    "settings-language-label",
    "common-save",
    "common-cancel",
    "region-na-west01",
    "region-eu-uk01",
    "region-eu-west02",
    "region-eu-asia01",
    "region-eu-asia02",
];

#[component]
pub fn FluentKeyPicker(
    /// Prefix or namespace to restrict keys (e.g., "auth-" or "settings-")
    #[prop(into, default = String::new())]
    prefix: String,
    #[prop(optional, into)]
    class: MaybeProp<String>,
    #[prop(optional, into)]
    required: Signal<bool>,
    #[prop(optional)]
    value: Option<RwSignal<String>>,
) -> impl IntoView {
    let i18n = expect_context::<I18n>();

    // Holds the current Combobox input / selected value
    //let selected_key = RwSignal::new(String::new());
    let selected_key = value.unwrap_or_else(|| RwSignal::new(String::new()));

    // Pre-filter keys belonging to the requested prefix/namespace
    let namespaced_keys: Vec<&'static str> = FLUENT_KEYS
        .iter()
        .copied()
        .filter(|k| prefix.is_empty() || k.starts_with(&prefix))
        .collect();

    // Filter the namespaced keys further as the user types in the Combobox
    let filtered_keys = {
        let namespaced_keys = namespaced_keys.clone();
        Memo::new(move |_| {
            let query = selected_key.get().trim().to_lowercase();
            namespaced_keys
                .iter()
                .copied()
                .filter(|k| query.is_empty() || k.to_lowercase().contains(&query))
                .collect::<Vec<_>>()
        })
    };

    // Adjust path relative to the current .rs file (e.g., from src/components/fluent_key_picker.rs -> ../locales/en-US/main.ftl)
    const DEFAULT_FTL: &str = include_str!("../../locales/en-US/main.ftl");


    let all_keys = Memo::new(move |_| {
        if let Some(v) = use_context::<RwSignal<u64>>() {
            v.track();
        }

        // 1. Extract top-level message keys from your default .ftl file
        let mut keys: std::collections::BTreeSet<String> = DEFAULT_FTL
            .lines()
            .filter(|line| {
                !line.is_empty()
                    && !line.starts_with('#')
                    && !line.starts_with(char::is_whitespace)
                    && !line.starts_with('-') // exclude Fluent terms (-term-name)
            })
            .filter_map(|line| line.split_once('=').map(|(k, _)| k.trim().to_string()))
            .filter(|k| !k.is_empty())
            .collect();

        // 2. Merge in keys stored in DB_TRANSLATIONS
        if let Ok(guard) = crate::models::localization::DB_TRANSLATIONS.read() {
            if let Some(store) = guard.as_ref() {
                for lang_map in store.values() {
                    keys.extend(lang_map.keys().cloned());
                }
            }
        }

        keys.into_iter().collect::<Vec<_>>()
    });

    // Match an exact valid key within the allowed namespace
    let valid_selected_key = Memo::new(move |_| {
        let current = selected_key.get();
        let trimmed = current.trim();
        namespaced_keys.iter().find(|&&k| k == trimmed).copied()
    });

    let label_text = if prefix.is_empty() {
        "Localization Key".to_string()
    } else {
        format!("Localization Key ({prefix}*)")
    };

    let sync_fluent_key = move |ev: leptos::ev::Event| {
        use leptos::wasm_bindgen::JsCast;
        if let Some(target) = ev.current_target().and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok()) {
            if let Ok(Some(input)) = target.query_selector("input") {
                if let Ok(html_input) = input.dyn_into::<leptos::web_sys::HtmlInputElement>() {
                    selected_key.set(html_input.value());
                }
            }
        }
    };

    view! {
        <Stack config=StackConfig::vertical(FlexGap::Medium) class={class}>
            <Field label={label_text} required={required} class="flex-grow-1">
                    <Caption2>"Select the Localized key for this text."</Caption2>
                    <div style="display: inline-flex; gap: 16px; align-items: center;" on:input=move |ev| sync_fluent_key(ev.into())
                        on:click=move |ev| sync_fluent_key(ev.into())
                        on:focusout=move |ev| sync_fluent_key(ev.into())
                    >
                        <Combobox  class="flex-grow-1"
                            bind=ComboboxBind {
                            value: selected_key.into(),
                            ..Default::default()
                            }
                            appearance=ComboboxAppearance { clearable: true,
                                placeholder: "Select or filter a translation key...".into(),
                                ..Default::default()
                            }
                        >
                            <For
                                each=move || filtered_keys.get()
                                key=|k| *k
                                children=move |k| {
                                    view! {
                                        <ComboboxOption value=k text=k />
                                    }
                                }
                            />
                        </Combobox>
                        <Badge appearance=BadgeAppearance::Filled>
                                {move || i18n.language.get().id}
                        </Badge>
                </div>
            </Field>

            // Preview card for the currently active language
            {move || match valid_selected_key.get() {
                Some(key) => {
                    // `i18n.tr(key)` automatically tracks `i18n.language.get()`
                    let translated = i18n.tr(key);
                    view! {
                        <Stack config=StackConfig::vertical(FlexGap::Small)>
                            <Caption1>{translated}</Caption1>
                        </Stack>
                    }
                    .into_any()
                }
                None => view! {
                    <Caption1>"Choose a valid key from the list above to preview its translation."</Caption1>
                }
                .into_any(),
            }}
        </Stack>
    }
}
