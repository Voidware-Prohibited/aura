use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_fluent::I18n;
use orbital::components::{Tag, Tooltip};

#[component]
pub fn ServerTag(
    #[prop(into)]
    server_tag: String,
) -> impl IntoView {
    let display_tag = server_tag.replace('-', " ");
    let href = format!("/servers/tag/{server_tag}/");
    view! {
        <a href=href class="server-tag-link">
            <Tag class="bg-blue">
                <span>{display_tag}</span>
            </Tag>
        </a>
    }
}
