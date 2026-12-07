use leptos::prelude::*;
use orbital::components::{Caption1, Divider, Flex, FlexAlign, FlexGap, FlexJustify, Icon, Tag};
use crate::components::icon_list_entry::IconListEntry;
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};
use crate::components::status_list_entry::StatusListEntry;

#[component]
pub fn SiteConfigurationOverviewEnvironment(

) -> impl IntoView {
    view! {
        <div class="site-configuration-overview-environment">
            <div style="display: flex; flex-wrap: wrap; gap: 8px;">
                <div style="display: flex">
                    <h3 style="display: inline-flex; margin: 0 8px 0 0; line-height: 80%">October Pegasus Red Trapezoid Iron</h3>
                </div>
                <div style="display: flex; gap: 8px; flex-grow: 1; flex-wrap: wrap">
                    <div style="display: flex; gap: 8px; flex-wrap: wrap; flex-grow: 1">
                        <Tag class="tag-compact">"ESRB E"</Tag>
                        <Tag class="tag-compact">"PEGI E"</Tag>
                    </div>
                    <div style="display: flex; gap: 8px; flex-wrap: wrap" >
                        <Tag class="tag-compact">"Public"</Tag>
                        <Tag class="tag-compact">"Release"</Tag>
                    </div>
                </div>

            </div>
            <div style="display: flex">
                <div style="display: flex; margin-right: 16px">
                    <Icon icon=icondata::FaDebianBrands width="32px" height="32px" class="debian-red"/>
                </div>
                <div style="flex-grow: 1">
                    <div style="display: block">
                        <div style="display: flex; flex-wrap: wrap; gap: 8px">
                            <StatusListEntry content="PostgreSQL v1.0.0 (localhost)"/>
                            <StatusListEntry content="Aevus v0.0.1 pre-alpha (000.00.00.00)"/>
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Aura v0.0.1 pre-alpha" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Anima v0.0.1 pre-alpha" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                    <div style="display: block">
                        <div style="display: flex; flex-wrap: wrap; gap: 8px;">
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="127.0.0.1:1234" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Debian Linux Docker Image" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="3.5 Ghz CPU 5070 GPU 64 GB RAM" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="rust version" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="2 Locales (fluent version)" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="2 System Themes" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
