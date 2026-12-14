use leptos::prelude::*;
use leptos_fluent::I18n;
use leptos_router::components::A;
use orbital::components::Caption2;

#[component]
pub fn LocalesBar(
    #[prop(into)] locales: Signal<Vec<String>>,
    #[prop(optional)] links: bool,
) -> impl IntoView {
    let i18n = expect_context::<I18n>();

    view! {
        <div
            style="display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 28px;"
            aria-label="Selected region locales"
        >
            <Show
                when=move || !locales.get().is_empty()
                fallback=|| view! { <Caption2>"No locales selected."</Caption2> }
            >
                <For
                    each=move || locales.get()
                    key=|code| code.clone()
                    children=move |code| {
                        let title = i18n
                            .languages
                            .iter()
                            .find(|l| l.id.to_string().eq_ignore_ascii_case(&code))
                            .map(|l| format!("{} ({})", l.name, l.id))
                            .unwrap_or_else(|| code.clone());
                        let href = format!("/config/servers/locales/{}", code);

                        let badge = view! {
                            <span
                                title=title
                                style="display: inline-flex; align-items: center; gap: 6px; padding: 2px 8px; border-radius: 4px; background: var(--colorNeutralBackground3); border: 1px solid var(--colorNeutralStroke2);"
                            >
                                <Caption2>{code}</Caption2>
                            </span>
                        };

                        if links {
                            view! {
                                <A href=href attr:style="text-decoration: none; color: inherit;">
                                    {badge}
                                </A>
                            }
                            .into_any()
                        } else {
                            badge.into_any()
                        }
                    }
                />
            </Show>
        </div>
    }
}
