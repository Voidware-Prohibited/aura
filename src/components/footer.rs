use leptos::prelude::*;
use orbital::components::{Caption1, Divider, Flex, FlexAlign, FlexGap, FlexJustify};

#[component]
pub fn AppFooter(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <footer class="orb-app-footer">
            <Divider />
            <div class="orb-app-footer-inner">
                <Flex
                    justify=FlexJustify::SpaceBetween
                    align=FlexAlign::Center
                    gap=FlexGap::Medium
                >
                    <Caption1>"© 2026 Aspira. All rights reserved."</Caption1>

                    <div class="orb-app-footer-links">
                        {children.map(|c| c())}
                    </div>
                </Flex>
            </div>
        </footer>
    }
}
