use leptos::prelude::*;
use orbital::components::{FlexGap, Icon, Stack, StackConfig, Tooltip};

#[component]
pub fn StatusSummaryPlatformIcons(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <Stack config=StackConfig::horizontal(FlexGap::Small)>
            <a href="/servers/platform/pc">
                <Tooltip content="PC Platform">
                    <Icon icon=icondata::BiDesktopRegular width="16px" height="16px" class="pc-chrome" />
                </Tooltip>
            </a>
            <a href="/servers/platform/ps5">
                <Tooltip content="Playstation 5">
                    <Icon icon=icondata::BsPlaystation width="16px" height="16px" class="playstation-blue" />
                </Tooltip>
            </a>
            <a href="/servers/platform/ps4">
                <Tooltip content="Playstation 4">
                    <Icon icon=icondata::BsPlaystation width="16px" height="16px" class="playstation-blue" />
                </Tooltip>
            </a>
            <a href="/servers/platform/xbox">
                <Tooltip content="XBox X/S">
                    <Icon icon=icondata::IoLogoXbox width="16px" height="16px" class="xbox-green" />
                </Tooltip>
            </a>
            <a href="/servers/platform/xbox">
                <Tooltip content="XBox One">
                    <Icon icon=icondata::IoLogoXbox width="16px" height="16px" class="xbox-green" />
                </Tooltip>
            </a>
            <a href="/servers/platform/switch2">
                <Tooltip content="Nintendo Switch 2">
                    <Icon icon=icondata::RiSwitchLogosFill width="16px" height="16px" class="nintendo-red" />
                </Tooltip>
            </a>
        </Stack>
    }
}
