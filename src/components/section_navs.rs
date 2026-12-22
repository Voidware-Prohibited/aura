use leptos::prelude::*;
use leptos_fluent::tr;
use leptos_router::hooks::{use_location, use_navigate};
use orbital::components::{Navigation, NavigationBody, NavigationCategory, NavigationCategoryHeader, NavigationConfig, NavigationDensity, NavigationItem, NavigationItemConfig, NavigationSubItem, NavigationSubItemGroup};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavLinkSpec {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: icondata::Icon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavSectionSpec {
    pub heading: &'static str,
    pub icon: Option<icondata::Icon>,
    pub items: Vec<NavLinkSpec>,
}

/// Shared sidebar renderer with active-route highlighting for each sub-shell
#[component]
pub fn ScopedSidebarNav(
    aria_label: &'static str,
    sections: Vec<NavSectionSpec>,
    #[prop(into)] title: TextProp,
) -> AnyView {
    let location = use_location();

    let route_entries: Vec<(&'static str, &'static str)> = sections
        .iter()
        .flat_map(|section| {
            section
                .items
                .iter()
                .map(move |item| (item.href, section.heading))
        })
        .collect();

    let initial_path = location.pathname.get_untracked();
    let initial_match = route_entries.iter().find(|(href, _)| {
        initial_path == *href
            || (*href != "/servers"
            && *href != "/config"
            && *href != "/user/prefs"
            && initial_path.starts_with(*href))
    });

    let initial_selected = initial_match.map(|(href, _)| (*href).to_string());

    // let mut initial_open: Vec<String> = sections
    //     .iter()
    //     .filter(|s| !s.heading.is_empty() && !s.items.is_empty())
    //     .map(|s| s.heading.to_string())
    //     .collect();
//
    // if let Some((_, category)) = initial_match {
    //     if !category.is_empty() && !initial_open.iter().any(|c| c == category) {
    //         initial_open.push((*category).to_string());
    //     }
    // }

    // By default, only open the section that the current page belongs to
    let initial_open: Vec<String> = initial_match
        .and_then(|(_, category)| (!category.is_empty()).then(|| vec![(*category).to_string()]))
        .unwrap_or_default();

    let selected_value = RwSignal::new(initial_selected);
    let open_categories = RwSignal::new(initial_open);
    let collapsed = RwSignal::new(false);

    #[cfg(not(feature = "ssr"))]
    Effect::new(move |_| {
        let path = location.pathname.get();
        let active_match = route_entries.iter().find(|(href, _)| {
            path == *href
                || (*href != "/servers"
                && *href != "/config"
                && *href != "/user/prefs"
                && path.starts_with(*href))
        });

        if let Some((matched_href, category)) = active_match {
            selected_value.set(Some((*matched_href).to_string()));
            if !category.is_empty() {
                open_categories.update(|open| {
                    if !open.iter().any(|c| c == category) {
                        open.push((*category).to_string());
                    }
                });
            }
        } else {
            selected_value.set(None);
        }
    });

    // Keep collapsible=true so NavigationInjection wires collapsed state into all child items/categories,
    // and also bind wrapper width so the rail visibly shrinks to icon-only width.
    let config = NavigationConfig::default()
        .with_selected_value(selected_value)
        .with_density(NavigationDensity::Compact)
        .with_open_categories(open_categories)
        .with_collapsible(true)
        .with_collapsed(collapsed);

    view! {
            <Navigation config=config>
                <NavigationBody slot>
                    {sections
                        .into_iter()
                        .map(|section| {
                            if section.heading.is_empty() {
                                section
                                    .items
                                    .into_iter()
                                    .map(|item| {
                                        let href = item.href;
                                        let item_config = NavigationItemConfig::new(href)
                                            .with_href(Signal::derive(move || href.to_string()));

                                        view! {
                                            <NavigationItem
                                                config=item_config
                                                icon=item.icon
                                            >
                                                {item.label}
                                            </NavigationItem>
                                        }
                                        .into_any()
                                    })
                                    .collect_view()
                                    .into_any()
                            } else {
                                let category_icon = section.icon.unwrap_or(icondata::AiFolderOutlined);

                                view! {
                                    <NavigationCategory value=section.heading>
                                        <NavigationCategoryHeader slot icon=category_icon>
                                            {section.heading}
                                        </NavigationCategoryHeader>
                                        <NavigationSubItemGroup>

                                        {section
                                            .items
                                            .into_iter()
                                            .map(|item| {
                                                let href = item.href;
                                                let sub_config = NavigationItemConfig::new(href)
                                                    .with_href(Signal::derive(move || href.to_string()));

                                                view! {
                                                    <NavigationSubItem
                                                        config=sub_config
                                                        icon=item.icon
                                                    >
                                                        {item.label}
                                                    </NavigationSubItem>
                                                }
                                            })
                                            .collect_view()}
                                    </NavigationSubItemGroup>
                                    </NavigationCategory>
                                }
                                .into_any()
                            }
                        })
                        .collect_view()}
                </NavigationBody>
            </Navigation>
    }
        .into_any()
}


/// 1. Game Servers Sub-Shell Navigation (`/servers/*`)
#[component]
pub fn GameServersNav() -> AnyView {
    let sections = vec![
        NavSectionSpec {
            heading: "Fleet & Control",
            icon: Option::from(icondata::AiDashboardOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Server Overview",
                    href: "/servers",
                    icon: icondata::AiDashboardOutlined,
                },
                NavLinkSpec {
                    label: "Live Console",
                    href: "/servers/console",
                    icon: icondata::AiCodeOutlined,
                },
                NavLinkSpec {
                    label: "Schedules & Restarts",
                    href: "/servers/schedules",
                    icon: icondata::AiClockCircleOutlined,
                },
            ],
        },
        NavSectionSpec {
            heading: "Gameplay & Moderation",
            icon: Option::from(icondata::AiDashboardOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Active Players",
                    href: "/servers/players",
                    icon: icondata::AiTeamOutlined,
                },
                NavLinkSpec {
                    label: "Bans & Whitelist",
                    href: "/servers/moderation",
                    icon: icondata::AiSafetyCertificateOutlined,
                },
                NavLinkSpec {
                    label: "Maps & Mods",
                    href: "/servers/mods",
                    icon: icondata::AiAppstoreOutlined,
                },
            ],
        },
    ];

    view! {
        <ScopedSidebarNav aria_label="Game Servers Navigation" sections=sections title=move || tr!("config-page-title")/>
    }
        .into_any()
}

/// 2. Server Settings Sub-Shell Navigation (`/config/*`)
#[component]
pub fn ServerSettingsNav() -> AnyView {
    let sections = vec![
        NavSectionSpec {
            heading: "",
            icon: Option::from(icondata::AiDashboardOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Overview",
                    href: "/config/",
                    icon: icondata::AiHomeOutlined,
                },
            ],
        },
        NavSectionSpec {
            heading: "General",
            icon: Option::from(icondata::CgOptions),
            items: vec![
                NavLinkSpec {
                    label: "Instance",
                    href: "/config/instance/",
                    icon: icondata::BsWindow,
                },
                NavLinkSpec {
                    label: "Appearance",
                    href: "/config/appearance/",
                    icon: icondata::BsBrush,
                },
                NavLinkSpec {
                    label: "Features",
                    href: "/config/features/",
                    icon: icondata::BiToggleLeftRegular,
                },
            ],
        },
        NavSectionSpec {
            heading: "Moderation",
            icon: Option::from(icondata::LuGavel),
            items: vec![
                NavLinkSpec {
                    label: "Rules",
                    href: "/config/rules/",
                    icon: icondata::BiNoEntryRegular,
                },
                NavLinkSpec {
                    label: "Sanctions",
                    href: "/config/sanctions/",
                    icon: icondata::FaHandcuffsSolid,
                },
                NavLinkSpec {
                    label: "Lists",
                    href: "/config/lists/",
                    icon: icondata::CgPlayListRemove,
                },
            ],
        },
        NavSectionSpec {
            heading: "Service",
            icon: Option::from(icondata::FaRankingStarSolid),
            items: vec![
                NavLinkSpec {
                    label: "Content Cycle",
                    href: "/config/content-cycle/",
                    icon: icondata::BiSunRegular,
                },
                NavLinkSpec {
                    label: "Events",
                    href: "/config/events/",
                    icon: icondata::AiCalendarOutlined,
                },
                NavLinkSpec {
                    label: "Community",
                    href: "/config/community/",
                    icon: icondata::LuUsers,
                },
                NavLinkSpec {
                    label: "Leaderboards",
                    href: "/config/leaderboards/",
                    icon: icondata::AiTrophyOutlined,
                },
                NavLinkSpec {
                    label: "Marketplace",
                    href: "/config/marketplace/",
                    icon: icondata::BiStoreAltRegular,
                },
                NavLinkSpec {
                    label: "DLC",
                    href: "/config/dlc/",
                    icon: icondata::BiCartDownloadRegular,
                },
                NavLinkSpec {
                    label: "Mods",
                    href: "/config/mods/",
                    icon: icondata::BiPackageRegular,
                },
                NavLinkSpec {
                    label: "Regions",
                    href: "/config/regions/",
                    icon: icondata::BiMapAltRegular,
                },
            ],
        },
        NavSectionSpec {
            heading: "Tools",
            icon: Option::from(icondata::AiToolOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Public Status Page",
                    href: "/config/status/",
                    icon: icondata::BsActivity,
                },
                NavLinkSpec {
                    label: "Blog",
                    href: "/config/blog/",
                    icon: icondata::BiNewsRegular,
                },
                NavLinkSpec {
                    label: "Replays",
                    href: "/config/replays/",
                    icon: icondata::BiMoviePlayRegular,
                },
                NavLinkSpec {
                    label: "Organization Profiles",
                    href: "/config/organization-profiles/",
                    icon: icondata::OcOrganizationSm,
                },
                NavLinkSpec {
                    label: "Player Profiles",
                    href: "/config/player-profiles/",
                    icon: icondata::ImProfile,
                },
                NavLinkSpec {
                    label: "Server Templates",
                    href: "/config/server-templates/",
                    icon: icondata::CgTemplate,
                },
                NavLinkSpec {
                    label: "Localization",
                    href: "/config/localization/",
                    icon: icondata::IoLanguage,
                },
                NavLinkSpec {
                    label: "Custom Properties",
                    href: "/config/custom-properties/",
                    icon: icondata::LuShapes,
                },
                NavLinkSpec {
                    label: "Scripts",
                    href: "/config/scripts/",
                    icon: icondata::BiCodeAltRegular,
                },
            ],
        },
        NavSectionSpec {
            heading: "Connections",
            icon: Option::from(icondata::LuUnplug),
            items: vec![
                NavLinkSpec {
                    label: "Game Servers",
                    href: "/config/nodes/",
                    icon: icondata::BiServerRegular,
                },
                NavLinkSpec {
                    label: "Game Servers Old",
                    href: "/config/servers/",
                    icon: icondata::BiServerRegular,
                },
                NavLinkSpec {
                    label: "Aevus Master Server",
                    href: "/config/aevus/",
                    icon: icondata::VsServerEnvironment,
                },
                NavLinkSpec {
                    label: "Archon",
                    href: "/config/archon/",
                    icon: icondata::AiCrownOutlined,
                },
                NavLinkSpec {
                    label: "EOS",
                    href: "/config/eos/",
                    icon: icondata::SiEpicgames,
                },
                NavLinkSpec {
                    label: "Steam",
                    href: "/config/steam/",
                    icon: icondata::BiSteam,
                },
                NavLinkSpec {
                    label: "Webhooks",
                    href: "/config/webhooks/",
                    icon: icondata::LuWebhook,
                },
                NavLinkSpec {
                    label: "Analytics",
                    href: "/config/analytics/",
                    icon: icondata::IoAnalytics,
                },
                NavLinkSpec {
                    label: "Integrations",
                    href: "/config/integrations/",
                    icon: icondata::FaCubesSolid,
                },
            ],
        },
        NavSectionSpec {
            heading: "Security",
            icon: Option::from(icondata::BiCheckShieldRegular),
            items: vec![
                NavLinkSpec {
                    label: "Users",
                    href: "/config/users/",
                    icon: icondata::LuUser,
                },
                NavLinkSpec {
                    label: "Roles",
                    href: "/config/roles/",
                    icon: icondata::AiLockOutlined,
                },
                NavLinkSpec {
                    label: "Secrets",
                    href: "/config/secrets/",
                    icon: icondata::BsKey,
                },
            ],
        },
        NavSectionSpec {
            heading: "System",
            icon: Option::from(icondata::FaGearsSolid),
            items: vec![
                NavLinkSpec {
                    label: "Updates",
                    href: "/config/updates/",
                    icon: icondata::AiCloudDownloadOutlined,
                },
                NavLinkSpec {
                    label: "Statistics",
                    href: "/config/stats/",
                    icon: icondata::ImStatsBars,
                },
                NavLinkSpec {
                    label: "Network",
                    href: "/config/network/",
                    icon: icondata::LuNetwork,
                },
                NavLinkSpec {
                    label: "Logging",
                    href: "/config/logging/",
                    icon: icondata::CgList,
                },
                NavLinkSpec {
                    label: "Backup",
                    href: "/config/backup/",
                    icon: icondata::LuDatabaseBackup,
                },
                NavLinkSpec {
                    label: "Operations",
                    href: "/config/operations/",
                    icon: icondata::BsLifePreserver,
                },
            ],
        },
    ];

    view! {
        <ScopedSidebarNav aria_label="Server Settings Navigation" sections=sections title=move || tr!("config-page-title")/>
    }
        .into_any()
}

/// 3. User Settings Sub-Shell Navigation (`/settings/*`)
#[component]
pub fn UserSettingsNav() -> AnyView {
    let sections = vec![
        NavSectionSpec {
            heading: "",
            icon: Option::from(icondata::AiDashboardOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Account",
                    href: "/user/prefs/account",
                    icon: icondata::AiUserOutlined,
                },
                NavLinkSpec {
                    label: "Profile",
                    href: "/settings",
                    icon: icondata::AiUserOutlined,
                },
                NavLinkSpec {
                    label: "Appearance",
                    href: "/user/prefs/appearance",
                    icon: icondata::AiUserOutlined,
                },
                NavLinkSpec {
                    label: "Accessibility",
                    href: "/user/prefs/accessibility",
                    icon: icondata::AiUserOutlined,
                },
            ],
        },
        NavSectionSpec {
            heading: "Security",
            icon: Option::from(icondata::AiDashboardOutlined),
            items: vec![
                NavLinkSpec {
                    label: "Notifications",
                    href: "/settings/notifications",
                    icon: icondata::AiBellOutlined,
                },
                NavLinkSpec {
                    label: "Sessions",
                    href: "/settings/security",
                    icon: icondata::AiLockOutlined,
                },
                NavLinkSpec {
                    label: "API Tokens",
                    href: "/settings/tokens",
                    icon: icondata::AiKeyOutlined,
                },
            ],
        },
    ];

    view! {
        <ScopedSidebarNav aria_label="User Settings Navigation" sections=sections title=move || tr!("user-prefs-page-title")/>
    }
        .into_any()
}
