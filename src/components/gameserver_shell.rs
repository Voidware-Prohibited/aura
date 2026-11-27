use crate::components::section_navs::GameServersNav;
use leptos::prelude::*;
use leptos_router::components::Outlet;
use orbital::components::{Button, ButtonAppearance, Flex, FlexGap, Icon, Material, MaterialElevation, MaterialVariant, Menu, MenuItem, MenuTrigger, PresenceBadge, PresenceStatus};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameServerOption {
    pub id: String,
    pub name: String,
    pub badge_bg: String,
    pub badge_fg: String,
    pub status: PresenceStatus,
}

/// Shared context so any child page inside `/servers/*` can read the active server ID
#[derive(Clone, Copy)]
pub struct SelectedServerContext(pub RwSignal<String>);

#[component]
pub fn GameServerSelector(
    servers: RwSignal<Vec<GameServerOption>>,
    selected_id: RwSignal<String>,
) -> AnyView {
    let current_server = move || {
        let list = servers.get();
        let active = selected_id.get();
        list.iter()
            .find(|s| s.id == active)
            .cloned()
            .or_else(|| list.into_iter().next())
    };

    view! {
        <div style="display: flex; flex-direction: column; gap: 6px; width: 100%; padding: 16px">
            <Menu on_select=move |id: String| selected_id.set(id)>
                <MenuTrigger slot>
                    <div style="width: 100%;">
                        <Button appearance=ButtonAppearance::Subtle>
                            <div style="display: flex; align-items: center; justify-content: space-between; gap: 10px; width: 100%; min-width: 190px; padding: 2px 0;">
                                {move || match current_server() {
                                    Some(srv) => view! {
                                        <ServerLabelPill server=srv />
                                    }.into_any(),
                                    None => view! {
                                        <span style="opacity: 0.7;">"No servers available"</span>
                                    }.into_any(),
                                }}
                                <span style="display: inline-flex; flex-shrink: 0; opacity: 0.75;">
                                    <Icon icon=icondata::AiDownOutlined width="14px" height="14px" />
                                </span>
                            </div>
                        </Button>
                    </div>
                </MenuTrigger>

                <div style="max-height: 280px; width: 240px; max-width: 100%; overflow-y: auto; overflow-x: hidden; box-sizing: border-box; display: flex; flex-direction: column;">
                    {move || {
                        servers
                            .get()
                            .into_iter()
                            .map(|srv| {
                                let id = srv.id.clone();
                                view! {
                                    <MenuItem value=id>
                                        <div style="padding: 3px 0; width: 100%; min-width: 0;">
                                            <ServerLabelPill server=srv />
                                        </div>
                                    </MenuItem>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </Menu>
        </div>
    }
        .into_any()
}

/// Renders a server label with its custom background color and an Orbital PresenceBadge
/// superimposed on the top-left corner of the label background.
#[component]
fn ServerLabelPill(server: GameServerOption) -> impl IntoView {
    let pill_style = format!(
        "display: inline-flex; align-items: center; padding: 4px 10px; border-radius: 6px; background: {}; color: {}; font-size: 0.825rem; font-weight: 600; line-height: 1.25; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 175px;",
        server.badge_bg, server.badge_fg
    );
    let title_text = server.name.clone();

    view! {
        <div style="position: relative; display: inline-flex; align-items: center; padding-top: 3px; padding-left: 3px;">
            <span style=pill_style title=title_text>
                {server.name}
            </span>

            <span style="position: absolute; top: 0; left: 0; line-height: 0; pointer-events: none;">
                <PresenceBadge status=server.status />
            </span>
        </div>
    }
}

/// Dedicated sub-shell for `/servers/*` with the server dropdown above `<GameServersNav />`
#[component]
pub fn GameServersSubShell() -> AnyView {
    // Replace with a Resource fetching your actual game servers from the backend
    let servers = RwSignal::new(vec![
        GameServerOption {
            id: "us-west-1".into(),
            name: "US-West Ranked #1".into(),
            badge_bg: "#1e3a8a".into(),
            badge_fg: "#ffffff".into(),
            status: PresenceStatus::Available,
        },
        GameServerOption {
            id: "eu-central-1".into(),
            name: "EU-Central Arena".into(),
            badge_bg: "#065f46".into(),
            badge_fg: "#ffffff".into(),
            status: PresenceStatus::Busy,
        },
        GameServerOption {
            id: "ap-east-1".into(),
            name: "AP-East Sandbox".into(),
            badge_bg: "#7c2d12".into(),
            badge_fg: "#ffffff".into(),
            status: PresenceStatus::Offline,
        },
    ]);

    let selected_id = RwSignal::new("us-west-1".to_string());
    provide_context(SelectedServerContext(selected_id));

    view! {
        <div data-testid="flex-preview" style="display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 16px; width: 100%; align-items: start;">
            <Flex vertical=true gap=FlexGap::Large>
                <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Resting>
                    <div>
                        <GameServerSelector servers=servers selected_id=selected_id />
                    </div>
                </Material>

                <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Resting>
                    <div>
                        <GameServersNav />
                    </div>
                </Material>
            </Flex>

            <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Resting>
                <div style="padding: 16px;">
                   <Outlet />
                </div>
            </Material>
         </div>
    }
        .into_any()
}
