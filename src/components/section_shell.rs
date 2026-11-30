use leptos::prelude::*;
use leptos_fluent::tr;
use leptos_router::components::Outlet;
use orbital::components::{Aside, Content, ContentWithAside, Flex, FlexGap, Material, MaterialElevation, MaterialVariant};

#[component]
pub fn SectionSubShell(
    /// The area-specific `<Navigation>` sidebar
    sidebar: ViewFn,
) -> impl IntoView {
    view! {
        <div data-testid="flex-preview" style="display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 16px; width: 100%; align-items: start;">
            <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Resting>
                <div>
                    {sidebar.run()}
                </div>
            </Material>
            <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Resting>
                <div style="padding: 16px;">
                   <Outlet />
                </div>
            </Material>
         </div>
    }
}
