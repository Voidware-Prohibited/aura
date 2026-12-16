use leptos::{component, view, IntoView};
use orbital::components::{Button, MessageBar, MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarTitle};
use orbital_base_components::{ButtonSize, MessageBarLayout};

#[component]
pub fn SystemUpdateBar(

) -> impl IntoView {
    view! {
            <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                <MessageBarActions>
                    <Button size=ButtonSize::Small>"Update Now"</Button>
                </MessageBarActions>
            </MessageBar>
    }
}