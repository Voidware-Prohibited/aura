use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_fluent::I18n;
use orbital::components::{Text, TextTag, Tooltip};

#[component]
pub fn StatusListEntry(
    #[prop(into)]
    content: String,
    #[prop(default = true, optional, into)]
    show_tooltip: bool,
) -> impl IntoView {
    view! {
        <div class="status-list-entry">
            {if show_tooltip {
                    view! {
                        <Tooltip content="Status">
                            <div class="status-list-entry-orb"></div>
                        </Tooltip>
                    }.into_any()
                } else {
                    view! {
                        <div class="status-list-entry-orb"></div>
                    }.into_any()
                    }
                }
            <div class="status-list-entry-orb-text-container">
                <Text tag=TextTag::Span>
                    {content}
                </Text>
            </div>
        </div>
    }
}
