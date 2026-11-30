use leptos::prelude::*;
use orbital::components::{Card, CardContent, CardHeader, CardHeaderDescription, Flex, FlexGap, FlexWrap, Subtitle1, Title3};
use crate::components::server_status_summary_widget::ServerStatusSummaryWidget;

#[component]
pub fn Status() -> impl IntoView {
    use crate::components::status_backend::StatusBackend;
    view! {
        <div data-testid="status-page" class="w-full h-full">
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