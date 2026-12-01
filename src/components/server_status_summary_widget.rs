use leptos::prelude::*;
use orbital::components::{ActionMenuButton, ActionMenuItems, Badge, BadgeAppearance, BadgeColor, Button, ButtonAppearance, ButtonSize, Caption1, Caption1Strong, Caption2, Divider, Flex, FlexAlign, FlexGap, FlexJustify, Icon, Image, ImageConfig, ImageShape, List, ListItem, Material, MaterialElevation, MaterialVariant, MenuItem, PresenceBadge, PresenceStatus, Stack, StackConfig, Tag, TagGroup, TagSize, Text, TextTag, Tooltip};
use orbital_charts::{AreaChart, SeriesDef, AxisDef, GridConfig, LegendConfig, TooltipConfig, PlotInset, SeriesLabelConfig};
use orbital_primitives::PresenceBadgeSize;
use crate::components::icon_list_entry::IconListEntry;
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};
use crate::components::region_tag::RegionTag;
use crate::components::server_tag::ServerTag;
use crate::components::status_backend::StatusBackend;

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

                    <AreaChart
                        series=series
                        x_axis=x_axis
                        y_axis=y_axis
                        grid=grid
                        width=380.0
                        height=140.0
                        margin=margin
                        class="server-status-summary-area-chart"
                    />
                    <div data-testid="tag-group-preview" style="margin-top: 8px; margin-bottom: 4px;">
                        <TagGroup size=Signal::from(TagSize::Small)>
                            <ServerTag server_tag="Chrome-Ronin" />
                            <a href="/servers/tag/Chrome-Ronin/" class="tag-link"><Tag>"Chrome Ronin"</Tag></a>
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
                            <div style="display: inline-flex; flex-grow: 1">
                                <div style="flex-grow: 1; width: 80%">
                                    <div style="display: inline; height: 14px; width: 14px; vertical-align: sub; margin-right: 4px">
                                        <Tooltip content="Game Name">
                                            <Icon icon=icondata::BiWindowAltRegular on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                        </Tooltip>
                                    </div>
                                    <div style="display: inline-flex; width: 260px; height: 20px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                        <Tooltip content="CHROME RONIN (International)[ESRB/PEGI](Localized)">
                                            <Text class="truncated" truncate=true tag=TextTag::Span>CHROME RONIN (International)[ESRB/PEGI](Localized)</Text>
                                        </Tooltip>
                                    </div>
                                </div>
                                <div style="display: inline-flex; flex-grow: 1; width: 20%">
                                    <div style="display: inline; margin-right: 4px">
                                        <Tooltip content="Release version">
                                            <Icon icon=icondata::BiPackageRegular on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                        </Tooltip>
                                    </div>
                                    <div style="display: inline-flex; flex-grow: 1; height: 20px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">
                                        <Tooltip content="v0.0.01 pre-alpha [experimental]">
                                            <Text class="truncated" tag=TextTag::Span>v0.0.01 pre-alpha [experimental]</Text>
                                        </Tooltip>
                                    </div>
                                </div>
                            </div>
                        </ListItem>
                        <ListItem>
                            <div style="display: inline-flex; flex-grow: 1">
                                <div style="flex-grow: 1">
                                    <Icon icon=icondata::CgGames on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                    <Text tag=TextTag::Span>Super Awesome Game Mode Name 2: Electric Booglaoo</Text>
                                </div>
                                <div>
                                    <Icon icon=icondata::AiUserOutlined on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                    <Text tag=TextTag::Span>50/100</Text>
                                </div>
                            </div>
                        </ListItem>
                    </List>
                    <ListItem>
                            <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                <Text tag=TextTag::Span>Platform(s)</Text>
                                <div style="display: inline;">
                                    <Icon icon=icondata::AiDesktopOutlined on_click=Callback::new(|_| {}) width="14px" height="14px" />
                                    <Icon icon=icondata::BsPlaystation on_click=Callback::new(|_| {}) width="12px" height="12px" />
                                    <Icon icon=icondata::BsXbox on_click=Callback::new(|_| {}) width="12px" height="12px" />
                                    <Icon icon=icondata::BsNintendoSwitch on_click=Callback::new(|_| {}) width="12px" height="12px" />
                                </div>
                            </Stack>
                    </ListItem>
                    <ListItem>
                            <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                <div style="display: inline;">
                                    <Text tag=TextTag::Span>Host</Text>
                                    <Icon icon=icondata::FaDebianBrands on_click=Callback::new(|_| {}) width="13px" height="13px" />
                                    <Text tag=TextTag::Span>AWS Linux Server node #1234 (US/Pacific)</Text>
                                </div>
                                <div style="display: inline;">
                                    <Text tag=TextTag::Span>Cluster</Text>
                                    <Text tag=TextTag::Span>AWS Linux Server node #1234 (US/Pacific)</Text>
                                </div>
                            </Stack>
                    </ListItem>
                    <ListItem>
                            <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                <Icon icon=icondata::AiClockCircleOutlined on_click=Callback::new(|_| {}) />
                                <Text tag=TextTag::Span>00:00:00 Jan 01 0000 (000 Days Ago)</Text>
                            </Stack>
                    </ListItem>
                    <ListItem>
                            <Stack config=StackConfig::horizontal(FlexGap::Medium)>
                                <IconListEntry label="game-name" icon=icondata::BiWindowAltRegular content="CHROME RONIN (International)[ESRB/PEGI](Localized)" show_tooltip=true truncate=true width=260usize />
                                <IconListEntry label="game-name" icon=icondata::BiPackageRegular content="v0.0.01 pre-alpha [experimental]" show_tooltip=true truncate=true width=50usize />
                            </Stack>
                    </ListItem>
                    <div style="float: right">
                        <Button icon=icondata::BsGear size=ButtonSize::Small appearance=ButtonAppearance::Subtle />
                        <Button icon=icondata::AiCodeOutlined size=ButtonSize::Small appearance=ButtonAppearance::Subtle />
                        <ActionMenuButton appearance=ButtonAppearance::Primary icon=icondata::BiResetRegular size=ButtonSize::Small>
                            "Reset"
                            <ActionMenuItems slot>
                                <MenuItem value="reboot".to_string()>"Reboot"</MenuItem>
                            </ActionMenuItems>
                        </ActionMenuButton>
                    </div>

                    <StatusBackend />
                </div>
            </Material>
        </div>
    }
}
