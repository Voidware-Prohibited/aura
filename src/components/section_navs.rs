use leptos::prelude::*;
use leptos_fluent::tr;
use leptos_router::hooks::{use_location, use_navigate};
use orbital::components::Icon;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavLinkSpec {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: icondata::Icon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavSectionSpec {
    pub heading: &'static str,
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
    let navigate = use_navigate();

    view! {
        <nav
            aria-label=aria_label
            style="display: flex; flex-direction: column; gap: 18px; padding: 12px; border-radius: 8px; background: var(--colorNeutralBackground2, rgba(128,128,128,0.06)); border: 1px solid var(--colorNeutralStroke2, rgba(128,128,128,0.18));"
        >
        <h1 style="font-size: 22px; font-weight: 500; margin: 4px 0 0 10px;">{move || title.get()}</h1>
            {sections
                .into_iter()
                .map(|section| {
                    let navigate = navigate.clone();
                    view! {
                        <div style="display: flex; flex-direction: column; gap: 4px;">
                            <div style="padding: 4px 10px; font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; opacity: 0.65;">
                                {section.heading}
                            </div>

                            {section
                                .items
                                .into_iter()
                                .map(|item| {
                                    let navigate = navigate.clone();
                                    let href = item.href;
                                    let is_active = move || {
                                        let path = location.pathname.get();
                                        path == href || (href != "/servers" && href != "/config" && href != "/user/prefs" && path.starts_with(href))
                                    };

                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| navigate(href, Default::default())
                                            style=move || {
                                                let active = is_active();
                                                format!(
                                                    "display: flex; align-items: center; gap: 10px; width: 100%; padding: 8px 10px; border: none; border-radius: 6px; cursor: pointer; text-align: left; font-size: 0.875rem; font-weight: {}; background: {}; color: inherit;",
                                                    if active { "600" } else { "400" },
                                                    if active {
                                                        "var(--colorNeutralBackground1Selected, rgba(128,128,128,0.18))"
                                                    } else {
                                                        "transparent"
                                                    }
                                                )
                                            }
                                        >
                                            <span style="display: inline-flex; flex-shrink: 0; opacity: 0.85;">
                                                <Icon icon=item.icon width="16px" height="16px" />
                                            </span>
                                            <span>{item.label}</span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                })
                .collect_view()}
        </nav>
    }
        .into_any()
}

/// 1. Game Servers Sub-Shell Navigation (`/servers/*`)
#[component]
pub fn GameServersNav() -> AnyView {
    let sections = vec![
        NavSectionSpec {
            heading: "Fleet & Control",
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
            heading: "Instance Configuration",
            items: vec![
                NavLinkSpec {
                    label: "General & Site Name",
                    href: "/config",
                    icon: icondata::AiSettingOutlined,
                },
                NavLinkSpec {
                    label: "Backend Nodes",
                    href: "/config/nodes",
                    icon: icondata::AiClusterOutlined,
                },
            ],
        },
        NavSectionSpec {
            heading: "Integrations",
            items: vec![
                NavLinkSpec {
                    label: "Master Server",
                    href: "/config/secrets",
                    icon: icondata::AiKeyOutlined,
                },
                NavLinkSpec {
                    label: "Webhooks & Alerts",
                    href: "/config/webhooks",
                    icon: icondata::AiApiOutlined,
                },
            ],
        },
        NavSectionSpec {
            heading: "Security & Integrations",
            items: vec![
                NavLinkSpec {
                    label: "HMAC Keys & Secrets",
                    href: "/config/secrets",
                    icon: icondata::AiKeyOutlined,
                },
                NavLinkSpec {
                    label: "Roles & Access",
                    href: "/config/roles",
                    icon: icondata::AiUserSwitchOutlined,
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
