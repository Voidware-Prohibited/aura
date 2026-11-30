use leptos::prelude::*;
use leptos_fluent::I18n;
use orbital::components::{Select, SelectSize};

#[component]
pub fn LanguageSwitcherSmall() -> impl IntoView {
    let i18n = expect_context::<I18n>();
    let language_value = RwSignal::new(String::new());
    let selected_language_value = RwSignal::new(i18n.language.get_untracked().id.to_string());

    // Keep Select updated if language changes elsewhere
    Effect::new(move |_| {
        let current_id = i18n.language.get().id.to_string();
        if selected_language_value.get_untracked() != current_id {
            selected_language_value.set(current_id);
        }
    });

    view! {
        <Select bind=selected_language_value appearance=SelectSize::Small
            // aria-label="Language"
            on:change=move |ev| {
                let code = event_target_value(&ev);
                if let Some(lang) = i18n.languages.iter().find(|l| l.id.to_string() == code) {
                    i18n.language.set(lang);
                }
            }
        >
            {i18n
                .languages
                .iter()
                .map(|lang| {
                    let id = lang.id.to_string();
                    let name = lang.name;
                    view! {
                        <option
                            value=id.clone()
                            selected=move || i18n.language.get().id.to_string() == id
                        >
                            {name}
                        </option>
                    }
                })
                .collect_view()}
        </Select>
    }
}
