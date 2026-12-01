use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_fluent::I18n;
use orbital::components::{Tag, Tooltip};

#[component]
pub fn RegionTag(
    #[prop(into)]
    region_tag: String,
    #[prop(into)]
    region_name: Signal<String>,
) -> impl IntoView {
    let href = format!("/servers/region/{region_tag}");
    let i18n = expect_context::<I18n>();
    let translated_region = Signal::derive(move || i18n.tr(&region_name.get()));
    view! {
        <a href=href class="region-tag-link">
            <Tooltip content=translated_region>
                <Tag class="region-tag bg-blue">
                    <span class="region-tag">{region_tag}</span>
                </Tag>
            </Tooltip>
        </a>
    }
}
