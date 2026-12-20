use leptos::{component, view, IntoView};
use crate::components::system_update_bar::SystemUpdateBar;

#[component]
pub fn SystemAlertBar(

) -> impl IntoView {
    view! {
            <SystemUpdateBar />
    }
}