use icondata as i;
use leptos::ev::resize;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};
use orbital::components::{
    Button, ButtonAppearance, ButtonSize, Flex, FlexAlign, FlexGap, Icon, Tag, TagGroup,
};

#[component]
pub fn ScrollableTagGroup(
    /// Tag labels to display
    #[prop(into)]
    tags: Signal<Vec<String>>,
    /// Optional currently selected tag
    #[prop(optional)]
    selected: Option<RwSignal<Option<String>>>,
) -> impl IntoView {
    let viewport_ref = NodeRef::<html::Div>::new();
    let can_scroll_left = RwSignal::new(false);
    let can_scroll_right = RwSignal::new(false);

    // Recompute whether hidden content exists to the left or right
    let update_scroll_buttons = move || {
        let Some(el) = viewport_ref.get_untracked() else {
            return;
        };
        let html_el: &HtmlElement = el.as_ref();
        let scroll_left = html_el.scroll_left();
        let client_width = html_el.client_width();
        let scroll_width = html_el.scroll_width();

        // 1px tolerance handles subpixel fractional scaling on high-DPI displays
        can_scroll_left.set(scroll_left > 1);
        can_scroll_right.set(scroll_left + client_width < scroll_width - 1);
    };

    // Re-check overflow on mount and whenever `tags` changes
    Effect::new(move |_| {
        let _ = tags.get();
        request_animation_frame(move || update_scroll_buttons());
    });

    // Re-check overflow whenever the browser window resizes
    let resize_handle = window_event_listener(resize, move |_| {
        update_scroll_buttons();
    });
    on_cleanup(move || resize_handle.remove());

    // Scroll left (-1) or right (+1) by one tag's width + gap
    let scroll_one_tag = move |direction: i32| {
        let Some(el) = viewport_ref.get_untracked() else {
            return;
        };
        let html_el: &HtmlElement = el.as_ref();
        let current_left = html_el.scroll_left() as f64;
        let viewport_width = html_el.client_width() as f64;

        // Measure direct tag items inside TagGroup's inner flex container
        let tag_elements: Vec<HtmlElement> = html_el
            .first_element_child()
            .map(|group_el| {
                let children = group_el.children();
                (0..children.length())
                    .filter_map(|idx| children.item(idx))
                    .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
                    .collect()
            })
            .unwrap_or_default();

        if tag_elements.is_empty() {
            return;
        }

        // Gap between tags (matches CSS gap: 8px)
        let gap = 8.0_f64;

        let step_delta = if direction > 0 {
            // Find the first tag whose right edge extends past the visible right edge
            let right_edge = current_left + viewport_width;
            tag_elements
                .iter()
                .find(|tag| {
                    let left = tag.offset_left() as f64;
                    let width = tag.offset_width() as f64;
                    left + width > right_edge + 1.0
                })
                .map(|tag| (tag.offset_width() as f64) + gap)
                .unwrap_or_else(|| (tag_elements[0].offset_width() as f64) + gap)
        } else {
            // Find the rightmost tag whose left edge is clipped past the visible left edge
            tag_elements
                .iter()
                .rev()
                .find(|tag| (tag.offset_left() as f64) < current_left - 1.0)
                .map(|tag| -((tag.offset_width() as f64) + gap))
                .unwrap_or_else(|| -((tag_elements[0].offset_width() as f64) + gap))
        };

        let opts = ScrollToOptions::new();
        opts.set_left(step_delta);
        opts.set_behavior(ScrollBehavior::Smooth);
        html_el.scroll_by_with_scroll_to_options(&opts);
    };

    view! {
        <Flex align=FlexAlign::Center gap=FlexGap::Small class="scrollable-tag-bar">
            <Show when=move || can_scroll_left.get()>
                <Button
                    appearance=ButtonAppearance::Subtle
                    size=ButtonSize::Small
                    attr:aria_label="Scroll tags left"
                    on_click=Callback::new(move |_| scroll_one_tag(-1))
                >
                    <Icon icon=i::LuChevronLeft />
                </Button>
            </Show>

            <div
                node_ref=viewport_ref
                class="scrollable-tag-viewport"
                on:scroll=move |_| update_scroll_buttons()
            >
                <TagGroup class="scrollable-tag-group">
                    <For
                        each=move || tags.get()
                        key=|tag| tag.clone()
                        children=move |tag| {
                            let tag_for_click = tag.clone();
                            let tag_for_active = tag.clone();
                            view! {
                                <Tag
                                    on:click=move |_| {
                                        if let Some(sel) = selected {
                                            sel.set(Some(tag_for_click.clone()));
                                        }
                                    }
                                    attr:aria-current=move || {
                                        selected
                                            .and_then(|s| s.get())
                                            .map(|active| active == tag_for_active)
                                            .unwrap_or(false)
                                    }
                                >
                                    {tag}
                                </Tag>
                            }
                        }
                    />
                </TagGroup>
            </div>

            <Show when=move || can_scroll_right.get()>
                <Button
                    appearance=ButtonAppearance::Subtle
                    size=ButtonSize::Small
                    attr:aria_label="Scroll tags right"
                    on_click=Callback::new(move |_| scroll_one_tag(1))
                >
                    <Icon icon=i::LuChevronRight />
                </Button>
            </Show>
        </Flex>
    }
}
