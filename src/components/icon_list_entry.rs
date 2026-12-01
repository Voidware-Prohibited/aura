use leptos::prelude::*;
use leptos_fluent::move_tr;
use leptos_fluent::I18n;
use orbital::components::{Icon, Tag, Text, TextTag, Tooltip};

#[component]
pub fn IconListEntry(
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)]
    icon: Signal<icondata::Icon>,
    #[prop(into)]
    content: String,
    #[prop(default = false, optional, into)]
    show_tooltip: bool,
    #[prop(default = false, optional, into)]
    truncate: bool,
    #[prop(default = 240, optional)]
    width: usize,
) -> impl IntoView {
    let i18n = expect_context::<I18n>();
    let translated_label = Signal::derive(move || i18n.tr(&label.get()));
    let text = content.clone();
    let container_style = format!(
        "display: inline-flex; width: {width}px; height: 20px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis"
    );
    view! {
        <div>
            <div style="display: inline; height: 14px; width: 14px; vertical-align: sub; margin-right: 4px">
                {if show_tooltip {
                    view! {
                        <Tooltip content=translated_label>
                            <Icon icon=icon.get() width="14px" height="14px" />
                        </Tooltip>
                    }.into_any()
                } else {
                    view! {
                        <Icon icon=icon.get() width="14px" height="14px" />
                    }.into_any()
                    }
                }
            </div>
            <div style=container_style>
                {if truncate {
                    view! {
                        <Tooltip content=text.clone()>
                            <Text
                                class="truncate"
                                tag=TextTag::Span
                            >
                                {text}
                            </Text>
                        </Tooltip>
                    }
                    .into_any()
                } else {
                    view! {
                        <Text tag=TextTag::Span>
                            {text}
                        </Text>
                    }
                    .into_any()
                }}
            </div>
        </div>
    }
}
