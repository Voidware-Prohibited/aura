use leptos::prelude::*;
use orbital::components::{Caption1, Divider, Flex, FlexAlign, FlexGap, FlexJustify, Icon, Space, Tag};
use crate::components::icon_list_entry::IconListEntry;
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};
use crate::components::status_list_entry::StatusListEntry;
use crate::components::status_summary_platform_icons::StatusSummaryPlatformIcons;
use crate::components::status_summary_service_icons::StatusSummaryServiceIcons;

#[component]
pub fn ServerEnvironment(

) -> impl IntoView {
    view! {
        <div class="site-configuration-overview-environment">
            <div style="display: flex; flex-wrap: wrap; gap: 8px;">
                <div style="display: flex">
                    <h4 style="display: inline-flex; margin: 8px 0 0; line-height: 80%">Anima Backend</h4>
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
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Anima v0.0.1 pre-alpha" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                    <div style="display: block">
                        <div style="display: flex; flex-wrap: wrap; gap: 8px;">
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Debian Linux Docker Image" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="3.5 Ghz CPU 5070 GPU 64 GB RAM" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="rust version" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                </div>
            </div>
            <div style="display: flex">
                <h4 style="display: inline-flex; margin: 8px 0 0; line-height: 80%">Game Server Host</h4>
            </div>
            <div style="display: flex">
                <div style="display: flex; margin-right: 16px">
                    <Icon icon=icondata::ImWindows width="32px" height="32px" class="windows-blue"/>
                </div>
                <div style="flex-grow: 1">
                    <div style="display: block">
                        <div style="display: flex; flex-wrap: wrap; gap: 8px">
                            <StatusListEntry content="PostgreSQL v1.0.0 (localhost)"/>
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Unreal Engine v5.8.4" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Archon Remote API v0.0.1" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                    <div style="display: block">
                        <div style="display: flex; flex-wrap: wrap; gap: 8px;">
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="127.0.0.1:1234" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="Windows 11 Pro" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="3.5 Ghz CPU 5070 GPU 64 GB RAM" show_tooltip=true truncate=false width=150usize />
                            <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="rust version" show_tooltip=true truncate=false width=150usize />
                        </div>
                    </div>
                </div>
            </div>
            <Space class="w-full">
                <StatusSummaryPlatformIcons />
                <StatusSummaryServiceIcons />
            </Space>
        </div>
    }
}
