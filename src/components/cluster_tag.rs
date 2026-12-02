use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_fluent::I18n;
use orbital::components::{Tag, Tooltip};

#[component]
pub fn ClusterTag(
    #[prop(into)]
    tag: String,
) -> impl IntoView {
    let display_tag = tag.replace('-', " ");
    let href = format!("/cluster/{tag}/");
    let description = "Description derived from database";
    view! {
        <a href=href class="cluster-tag-link">
            <Tooltip content=description>
                <Tag class="cluster-tag bg-blue">
                    <span class="cluster-span">{display_tag}</span>
                </Tag>
            </Tooltip>
        </a>
    }
}
