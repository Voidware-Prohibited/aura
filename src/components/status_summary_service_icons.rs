use leptos::prelude::*;
use orbital::components::{FlexGap, Icon, Stack, StackConfig, Tooltip};

#[component]
pub fn StatusSummaryServiceIcons(
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <Stack config=StackConfig::horizontal(FlexGap::Medium)>
            <a href="/servers/service/eos">
                <Tooltip content="Epic Online Services">
                    <Icon icon=icondata::SiEpicgames width="15px" height="15px" class="online" />
                </Tooltip>
            </a>
            <a href="/servers/service/steam">
                <Tooltip content="Steam">
                    <Icon icon=icondata::BiSteam on_click=Callback::new(|_| {}) width="16px" height="16px" class="online" />
                </Tooltip>
            </a>
            <a href="/servers/service/textchat">
                <Tooltip content="Text Chat">
                    <Icon icon=icondata::BiChatSolid on_click=Callback::new(|_| {}) width="16px" height="16px" class="warning" />
                </Tooltip>
            </a>
            <a href="/servers/service/voicechat">
                <Tooltip content="Voice Chat">
                    <Icon icon=icondata::BiMicrophoneSolid on_click=Callback::new(|_| {}) width="16px" height="16px" class="offline" />
                </Tooltip>
            </a>
            <a href="/servers/service/moderation">
                <Tooltip content="Moderation">
                    <Icon icon=icondata::BiShieldAlt2Solid on_click=Callback::new(|_| {}) width="16px" height="16px" class="error" />
                </Tooltip>
            </a>
        </Stack>
    }
}
