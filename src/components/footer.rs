use leptos::prelude::*;
use orbital::components::{Caption1, Divider, Flex, FlexAlign, FlexGap, FlexJustify};
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};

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
                    <Caption1>"Powered by Aspira. Aura Frontend, Anima Backend"</Caption1>
                    <Caption1>"© 2026 Aspira. All rights reserved."</Caption1>

                    <div class="orb-app-footer-links">
                        <LanguageSwitcherSmall />
                        {children.map(|c| c())}
                    </div>
                </Flex>
            </div>
        </footer>
    }
}
