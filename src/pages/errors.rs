use leptos::prelude::*;
use leptos_fluent::{move_tr, tr};
use orbital::components::{Card, CardContent, CardHeader, CardHeaderDescription, EmptyState, Flex, FlexGap, FlexWrap, Material, Subtitle1, Title3, EMPTYSTATE_SAD_DOG_ILLUSTRATION};
use crate::app::{use_page_title, AppBarSection, AppBarTitle};
use crate::components::server_status_summary_widget::ServerStatusSummaryWidget;

#[component]
pub fn Error404() -> impl IntoView {
    if let Some(title) = use_context::<AppBarTitle>() {
        title.set(move_tr!("nav-dashboard"));
    }

    if let Some(section) = use_context::<AppBarSection>() {
        section.clear();
    }
    view! {
        <div data-testid="status-page" class="content-flex-container h-full">
            <Material>
                <EmptyState
                     message="404"
                     description="The requested resource could not be found."
                     illustration_src=EMPTYSTATE_SAD_DOG_ILLUSTRATION
                     illustration_alt="Sad dog with a tear"
                 />
            </Material>
        </div>
    }
}