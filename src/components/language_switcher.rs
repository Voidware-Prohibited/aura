use leptos::prelude::*;
use leptos_fluent::I18n;

#[component]
pub fn LanguageSwitcher() -> impl IntoView {
    let i18n = expect_context::<I18n>();

    view! {
        <select
            aria-label="Language"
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
        </select>
    }
}
