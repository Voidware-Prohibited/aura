use leptos::prelude::*;
use leptos_fluent::{move_tr, tr};
use crate::app::use_page_title;

#[component]
pub fn BlogIndex(
    // #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use_page_title(tr!("nav-blog"));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-blog"));
    });
    view! {
        <div>
            // {children.map(|c| c())}
            <span>"hey"</span>
        </div>
    }
}
