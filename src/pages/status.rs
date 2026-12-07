use leptos::prelude::*;
use leptos_fluent::{move_tr, tr};
use orbital::components::{Card, CardContent, CardHeader, CardHeaderDescription, Flex, FlexGap, FlexWrap, Subtitle1, Title3};
use crate::app::{use_page_title};
use crate::components::server_status_summary_widget::ServerStatusSummaryWidget;

#[component]
pub fn Status() -> impl IntoView {
    use crate::components::status_backend::StatusBackend;
    use_page_title(tr!("status-title"));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("status-title"));
    });
    view! {
        <div data-testid="status-page" class="content-flex-container h-full">
            <Flex gap=FlexGap::Medium full_width=true fill=true wrap=FlexWrap::Wrap class="w-full min-h-full content-start">
                <ServerStatusSummaryWidget />
                <ServerStatusSummaryWidget />
                <ServerStatusSummaryWidget />
                <ServerStatusSummaryWidget />
                <ServerStatusSummaryWidget />
                <ServerStatusSummaryWidget />
            </Flex>
        </div>
    }
}