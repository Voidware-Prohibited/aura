use crate::models::regions::{alpha2_to_flag_emoji, FlagOption};
use leptos::prelude::*;
use leptos_router::components::A;
use orbital::components::Caption2;

#[component]
pub fn FlagsBar(
    #[prop(into)] flags: Signal<Vec<FlagOption>>,
    #[prop(optional)] links: bool,
    #[prop(optional)] labels: bool,
) -> impl IntoView {
    view! {
        <div
            style="display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 28px;"
            aria-label="Selected region flags"
        >
            <Show
                when=move || !flags.get().is_empty()
                fallback=|| view! { <Caption2>"No flags selected."</Caption2> }
            >
                <For
                    each=move || flags.get()
                    key=|flag| flag.country_alpha2_code.clone()
                    children=move |flag| {
                        let code = flag.country_alpha2_code.clone();
                        let emoji = alpha2_to_flag_emoji(&code);
                        let title = format!("{} ({})", flag.display_name, code);
                        let href = format!("/config/servers/nation/{}", code.to_lowercase());

                        let badge = view! {
                            <span
                                title=title
                                style="display: inline-flex; align-items: center; gap: 6px; padding: 2px 8px; border-radius: 4px; background: var(--colorNeutralBackground3); border: 1px solid var(--colorNeutralStroke2);"
                            >
                                <span style="line-height: 1;">{emoji}</span>
                                {labels.then(|| view! { <Caption2>{code}</Caption2> })}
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
