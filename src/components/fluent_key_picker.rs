use leptos::prelude::*;
use leptos_fluent::I18n;
use orbital::components::{Badge, BadgeAppearance, Card, CardContent, CardHeader, Combobox, ComboboxAppearance, ComboboxBind, ComboboxOption, Field, Flex, FlexAlign, FlexGap, Stack, StackConfig, Subtitle2, Text};
use orbital::components::TextTag::Label;

/// Replace with your keys or `include!(concat!(env!("OUT_DIR"), "/fluent_keys.rs"));`
const FLUENT_KEYS: &[&str] = &[
    "auth-login-title",
    "auth-login-submit",
    "auth-logout-confirm",
    "settings-theme-label",
    "settings-language-label",
    "common-save",
    "common-cancel",
];

#[component]
pub fn FluentKeyPicker(
    /// Prefix or namespace to restrict keys (e.g., "auth-" or "settings-")
    #[prop(into, default = String::new())]
    prefix: String,
) -> impl IntoView {
    let i18n = expect_context::<I18n>();

    // Holds the current Combobox input / selected value
    let selected_key = RwSignal::new(String::new());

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

    // Match an exact valid key within the allowed namespace
    let valid_selected_key = Memo::new(move |_| {
        let current = selected_key.get();
        let trimmed = current.trim();
        namespaced_keys.iter().find(|&&k| k == trimmed).copied()
    });

    let label_text = if prefix.is_empty() {
        "Fluent Key".to_string()
    } else {
        format!("Fluent Key ({prefix}*)")
    };

    view! {
        <Stack config=StackConfig::vertical(FlexGap::Medium)>
            <Field label={label_text}>
                <Combobox
                    bind=ComboboxBind {
                    value: selected_key.into(),
                    ..Default::default()
                    }
                    appearance=ComboboxAppearance {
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
            </Field>

            // Preview card for the currently active language
            <Card>
                <CardHeader>
                    <Flex align=FlexAlign::Center gap=FlexGap::Small>
                        <Subtitle2>"Current Language Preview"</Subtitle2>
                        <Badge appearance=BadgeAppearance::Filled>
                            {move || i18n.language.get().id}
                        </Badge>
                    </Flex>
                </CardHeader>
                <CardContent>
                    {move || match valid_selected_key.get() {
                        Some(key) => {
                            // `i18n.tr(key)` automatically tracks `i18n.language.get()`
                            let translated = i18n.tr(key);
                            view! {
                                <Stack config=StackConfig::vertical(FlexGap::Small)>
                                    <Text>{format!("Key: {key}")}</Text>
                                    <Text>{translated}</Text>
                                </Stack>
                            }
                            .into_any()
                        }
                        None => view! {
                            <Text>"Choose a valid key from the list above to preview its translation."</Text>
                        }
                        .into_any(),
                    }}
                </CardContent>
            </Card>
        </Stack>
    }
}
