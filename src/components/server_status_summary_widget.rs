use leptos::prelude::*;
use orbital::components::{ActionMenuButton, ActionMenuItems, Badge, BadgeAppearance, BadgeColor, Button, ButtonAppearance, ButtonSize, Caption1, Caption1Strong, Caption2, Divider, Flex, FlexAlign, FlexGap, FlexJustify, Icon, Image, ImageConfig, ImageShape, List, ListItem, Material, MaterialElevation, MaterialVariant, MenuItem, MessageBar, MessageBarBody, MessageBarIntent, PresenceBadge, PresenceStatus, Space, Stack, StackConfig, Tag, TagGroup, TagSize, Text, TextTag, Tooltip};
use orbital_charts::{AreaChart, SeriesDef, AxisDef, GridConfig, LegendConfig, TooltipConfig, PlotInset, SeriesLabelConfig};
use orbital_primitives::PresenceBadgeSize;
use crate::components::cluster_tag::ClusterTag;
use crate::components::icon_list_entry::IconListEntry;
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};
use crate::components::region_tag::RegionTag;
use crate::components::server_tag::ServerTag;
use crate::components::status_backend::StatusBackend;
use crate::components::status_summary_platform_icons::StatusSummaryPlatformIcons;
use crate::components::status_summary_service_icons::StatusSummaryServiceIcons;

#[component]
pub fn ServerStatusSummaryWidget() -> impl IntoView {
    let times = vec![
        "0".to_string(),
        "1".to_string(),
        "2".to_string(),
        "3".to_string(),
        "4".to_string(),
        "5".to_string(),
        "6".to_string(),
    ];

    let labelconfig = SeriesLabelConfig {
        show: Some(true),
        formatter: None,
    };

    let series = vec![
        SeriesDef {
            id: "series-1".into(),
            label: Some("Series A".into()),
            data: Some(vec![34.0, 88.0, 42.0, 95.0, 48.0, 82.0, 38.0]),
            stack_group: None,
            area: Some(true),
            color: Some("#00f0ff".into()),
            show_markers: Some(true),
            ..Default::default()
        },
        SeriesDef {
            id: "series-2".into(),
            label: Some("Series B".into()),
            data: Some(vec![64.0, 31.0, 76.0, 44.0, 72.0, 36.0, 78.0]),
            stack_group: None,
            area: Some(true),
            color: Some("#b026ff".into()),
            show_markers: Some(true),
            label_config: Some(labelconfig),
            ..Default::default()
        },
        SeriesDef {
            id: "series-3".into(),
            label: Some("Series C".into()),
            data: Some(vec![25.0, 56.0, 22.0, 65.0, 30.0, 68.0, 45.0]),
            stack_group: None,
            area: Some(true),
            color: Some("#ff007f".into()),
            show_markers: Some(true),
            ..Default::default()
        },
    ];


    let x_axis = vec![AxisDef {
        data: Some(times),
        ..Default::default()
    }];

    let y_axis = vec![AxisDef {
        label: Some("Load".into()),
        min: Some(0.0),
        max: Some(100.0),
        ..Default::default()
    }];

    let grid = GridConfig {
        horizontal: true,
        vertical: true,
        ..Default::default()
    };

    let margin = PlotInset {
        top: 8.0,
        left: -16.0,
        right: -28.0,
        bottom: 32.0,
    };

    view! {
        <div class="server-status-summary-widget" style="flex: 1 0 400px; height: 600px; max-width: 400px;">
            <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Raised>
                // CONTAINER
                <div style="margin: 8px; overflow: hidden;" class="server-status-summary-container">
                    // HEADER
                    <div style="display:flex; height: fit-content;" class="server-status-summary-header">
                        <div style="height: fit-content; flex-grow: 1;" class="server-status-summary-header-left-slot">
                            <h2 style="font-size: 18px; font-weight: 500; margin: 2px 0;">
                                <PresenceBadge status=PresenceStatus::Available size=PresenceBadgeSize::ExtraLarge class="server-status-summary-presence"/>
                                <span class="server-status-summary-title-id">"[U21K]"</span>
                                <span class="server-status-summary-title">"[EN] PVP/PVE Requiem Survival #01 HARDCORE Realism, Mod list"</span>
                            </h2>
                        </div>
                        <div style="display: flex;" class="server-status-summary-header-right-slot">
                            <RegionTag region_tag="na-west" region_name="region-name-na-west"/>
                        </div>
                    </div>

                    <MessageBar intent=MessageBarIntent::Warning class="server-status-summary-message-bar"><MessageBarBody>"Unreachable: error sending request"</MessageBarBody></MessageBar>

                    <div class="server-status-summary-area-chart">
                        <AreaChart
                            series=series
                            x_axis=x_axis
                            y_axis=y_axis
                            grid=grid
                            width=380.0
                            height=140.0
                            margin=margin
                            tooltip=TooltipConfig::default()
                        />

                        <div style="display:inline-flex; margin-bottom: 4px; min-height: 20px">
                            <div style="display:flex; justify-content: center; align-items: center; width: 20px">
                                <div style="height: 7px; width: 7px; background-color: red">
                                </div>
                            </div>
                            <div style="display:inline-flex; justify-content: center; align-items: center">
                                <span class="aura-chart-legend-caption">CPU</span>
                            </div>
                            <div style="display:flex; justify-content: center; align-items: center; width: 20px">
                                <div style="height: 7px; width: 7px; background-color: green">
                                </div>
                            </div>
                            <div style="display:inline-flex; justify-content: center; align-items: center">
                                <span class="aura-chart-legend-caption">GPU</span>
                            </div>
                            <div style="display:flex; justify-content: center; align-items: center; width: 20px">
                                <div style="height: 7px; width: 7px; background-color: blue">
                                </div>
                            </div>
                            <div style="display:inline-flex; justify-content: center; align-items: center">
                                <span class="aura-chart-legend-caption">Memory</span>
                            </div>
                        </div>
                    </div>

                    <div data-testid="tag-group-preview" style="margin: 8px 10px 4px 10px; overflow: hidden">
                        <TagGroup size=Signal::from(TagSize::Small)>
                            <ServerTag server_tag="Chrome-Ronin" />
                            <Tag><a href="/servers/tag/Requiem/" class="tag-link">"Requiem"</a></Tag>
                            <Tag><a href="/servers/tag/Immersive/" class="tag-link">"Immersive"</a></Tag>
                            <Tag><a href="/servers/tag/Hardcore/" class="tag-link">"Hardcore"</a></Tag>
                            <Tag><a href="/servers/tag/Realism/" class="tag-link">"Realism"</a></Tag>
                            <Tag><a href="/servers/tag/PVP/" class="tag-link">"PVP"</a></Tag>
                            <Tag><a href="/servers/tag/Survival/" class="tag-link">"Survival"</a></Tag>
                            <Tag><a href="/servers/tag/Procedural/" class="tag-link">"Procedural"</a></Tag>
                        </TagGroup>
                    </div>
                    <List class="server-status-summary-list">
                        <ListItem>
                            <Stack config=StackConfig::horizontal(FlexGap::Medium) class="aura-info-field-stack">
                                <div style="display: inline-flex; flex-grow: 1; align-items: center; border: 0.5px solid var(--orb-color-border-default-hover); border-radius: 5px;">
                                    <div style="align-items: center; border-right: 0.5px solid var(--orb-color-border-default-hover);">
                                        <div style="align-items: center; display: flex; margin: 2px 8px">
                                            <div style="display: inline-flex; margin-right: 4px;">
                                                <Tooltip content="Address">
                                                    <Icon icon=icondata::BiGlobeRegular on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                                </Tooltip>
                                            </div>
                                            <div style="display: inline;">
                                                <Text tag=TextTag::Span>Address</Text>
                                            </div>
                                        </div>
                                    </div>
                                    <div style="margin: 2px 8px; flex-grow: 1;">
                                        <input type="text" class="aura-info-field-input" readonly value="123.456.789:1234" />
                                    </div>
                                    <div style="border-left: 0.5px solid var(--orb-color-border-default-hover);">
                                        <div style="display: flex; align-items: center; margin: 2px 8px; ">
                                            <Tooltip content="Copy to clipboard">
                                                <button class="aura-info-field-copy-button">
                                                    <Icon icon=icondata::BsCopy on_click=Callback::new(|_| {}) width="12px" height="12px" />
                                                </button>
                                            </Tooltip>
                                        </div>
                                    </div>
                                </div>
                            </Stack>
                        </ListItem>
                        <ListItem>
                                <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                    <IconListEntry label="game-name" icon=icondata::BiWindowAltRegular content="CHROME RONIN (International)[ESRB/PEGI](Localized)" show_tooltip=true truncate=true width=260usize />
                                    <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="v0.0.01 pre-alpha [experimental]" show_tooltip=true truncate=true width=50usize />
                                </Stack>
                        </ListItem>
                        <ListItem>
                                <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                    <IconListEntry label="game-name" icon=icondata::CgGames content="Super Awesome Game Mode Name 2: Electric Booglaoo" show_tooltip=true truncate=true width=260usize />
                                    <IconListEntry label="game-name" icon=icondata::AiUserOutlined content="50/100" show_tooltip=true truncate=false width=50usize />
                                </Stack>
                        </ListItem>
                        <ListItem>
                                <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                    <IconListEntry label="game-name" icon=icondata::CgSandClock content="00:00:00 Jan 01 0000 (000 Days Ago)" show_tooltip=true truncate=false width=260usize />
                                    <IconListEntry label="game-name" icon=icondata::BiStopwatchRegular content="Locked" show_tooltip=true truncate=false width=50usize />
                                </Stack>
                        </ListItem>
                        <ListItem>
                                <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                    <IconListEntry label="game-name" icon=icondata::FaDebianBrands content="us123a.uwu.cloudservernode.us1.com/24shjlsjlf/vkv390f/" content_class="subdued" show_tooltip=true truncate=false width=240usize />
                                    <div style="display: inline-flex;">
                                        <div style="display: inline; height: 14px; width: 14px; margin-right: 4px">
                                            <Tooltip content="Cluster">
                                                <Icon icon=icondata::AiClusterOutlined width="14px" height="14px" />
                                            </Tooltip>
                                        </div>
                                        <div style="display: inline-flex; width: 60px; height: 20px; white-space: nowrap;">
                                            <ClusterTag tag="Jupiter" />
                                        </div>
                                    </div>
                                </Stack>
                        </ListItem>
                        <ListItem>
                            <Space class="w-full">
                                <StatusSummaryPlatformIcons />
                                <StatusSummaryServiceIcons />
                            </Space>
                        </ListItem>
                    </List>

                    <div style="display: flex; float: right" class="server-status-summary-admin-row">
                        <Button icon=icondata::BsGear size=ButtonSize::Small appearance=ButtonAppearance::Subtle />
                        <Button icon=icondata::AiCodeOutlined size=ButtonSize::Small appearance=ButtonAppearance::Subtle />
                        <ActionMenuButton appearance=ButtonAppearance::Primary icon=icondata::BiResetRegular size=ButtonSize::Small>
                            "Reset"
                            <ActionMenuItems slot>
                                <MenuItem value="reboot".to_string()>"Reboot"</MenuItem>
                            </ActionMenuItems>
                        </ActionMenuButton>
                    </div>

                    // <StatusBackend />
                </div>
            </Material>
        </div>
    }
}
