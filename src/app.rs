//! Dashboard shell with auth gates and theme/density controls.

use leptos::prelude::*;
use leptos_fluent::{leptos_fluent, move_tr, tr, I18n};
use leptos_meta::*;
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::StaticSegment;
use orbital::components::{
    AppBar, AppBarLeading, AppBarMaterial, AppBarPosition, AppBarTrailing, Button, ButtonAppearance, Card, CardContent, CardHeader,
    CardHeaderDescription, Flex, FlexAlign, FlexGap, MaterialCorners, MaterialElevation,
    MaterialVariant, Subtitle1, Title3,
};
use orbital::routes::RequireAuthenticated;
use orbital::{
    init_auth_resource, orbital_shell_with_meta, provide_auth_context, AuthSession,
    AuthenticatedUser, OrbitalDocumentMeta,
};
use orbital_primitives::Switch;
#[cfg(feature = "hydrate")]


use orbital_theme::{set_density, set_theme_mode};
use orbital_theme::{Density, OrbitalThemeProvider, Theme, ThemeMode};
use crate::components;
use crate::components::gameserver_shell::{GameServersSubShell};
use crate::components::message_menu::{MessageCategory, MessageEntry, MessageMenu, MessageSeverity};
use crate::components::nav_state::MenuNode;
use crate::components::notification_menu::{NotificationCategory, NotificationEntry, NotificationMenu, NotificationSeverity};
use crate::components::section_navs::{GameServersNav, ServerSettingsNav, UserSettingsNav};
use crate::components::section_shell::SectionSubShell;
use crate::pages::blog::BlogIndex;
use crate::pages::site_configuration_appearance::SiteConfigurationAppearance;
use crate::pages::site_configuration_overview::SiteConfigurationOverview;
use crate::pages::site_configuration_secrets::SiteConfigurationSecrets;
use crate::pages::user_prefs::UserPrefs;
use crate::pages::userprefs_appearance_page::UserPrefsAppearancePage;
use crate::theme_prefs::{
    load_prefs, persist_theme_effect, DensityWire, ThemeModeWire, ThemePrefs,
};

#[component]
pub fn I18nProvider(children: Children) -> impl IntoView {
    leptos_fluent! {
        children: children(),
        locales: "./locales",
        languages: "./locales/languages.json5",
        default_language: "en-US",
        // check_translations: "./src/**/*.rs",
        sync_html_tag_lang: true,
        initial_language_from_url_param: true,
        set_language_to_url_param: true,
    }
}

/// SSR document shell.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    orbital_shell_with_meta(
        options,
        OrbitalDocumentMeta {
            title: "AURA",
            favicon_href: "/favicon.ico",
            apple_touch_icon_href: None,
        },
        || view! { <App/> },
    )
}

#[component]
fn ProtectedSiteConfig() -> impl IntoView {
    use crate::components::auth_guard::RequireRole;
    use crate::entities::user::Role;
    view! {
        <RequireRole min_role=Role::User>
            <crate::pages::site_configuration_general::SiteConfigurationGeneral />
        </RequireRole>
    }
}

#[component]
fn ServerSettingsShell() -> impl IntoView {
    use crate::components::auth_guard::RequireRole;
    use crate::entities::user::Role;

    view! {
        <RequireRole min_role=Role::Moderator>
            <SectionSubShell sidebar=ViewFn::from(|| view! { <ServerSettingsNav /> }) />
        </RequireRole>
    }
}

#[component]
fn UserSettingsShell() -> impl IntoView {
    view! {
        <SectionSubShell sidebar=ViewFn::from(|| view! { <UserSettingsNav /> }) />
    }
}


/// Root: auth context + theme provider + routes.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    use crate::components::footer::AppFooter;
    use crate::components::auth_guard::RequireRole;
    use leptos::ev::Event;

    // let auth = provide_auth_context(AuthSession::default());
    // let _auth_resource = init_auth_resource(auth.clone());

    let auth = provide_auth_context(AuthSession::default());

    let session_resource = Resource::new(
        || (),
        |_| crate::server::auth::get_current_session(),
    );

    Effect::new(move |_| match session_resource.get() {
        Some(Ok(Some(user))) => {
            auth.session().set(AuthSession::Authenticated(user));
        }
        Some(Ok(None)) | Some(Err(_)) => {
            auth.session().set(AuthSession::default());
        }
        None => {}
    });

    let prefs = load_prefs();
    let theme = RwSignal::new(prefs.to_theme());

    // Re-sync from browser storage on client hydration before persisting changes
    Effect::new(move |_| {
        let client_prefs = load_prefs();
        theme.set(client_prefs.to_theme());
    });

    provide_context(prefs);

    let auth = provide_auth_context(AuthSession::default());
    let _auth_resource = init_auth_resource(auth.clone());
    use crate::entities::user::Role;

    let prefs = load_prefs();
    let theme = RwSignal::new(prefs.to_theme());
    provide_context(theme);
    persist_theme_effect(theme);

    // BEGIN Track Scrolling State
    let header_hidden = RwSignal::new(false);
    let last_scroll_top = RwSignal::new(0.0_f64);

    let on_main_scroll = move |ev: Event| {
    let target = event_target::<leptos::web_sys::HtmlElement>(&ev);
    let current = target.scroll_top() as f64;
    let previous = last_scroll_top.get_untracked();

    if current <= 10.0 {
        // Always show when near the top of the page
        header_hidden.set(false);
    } else if current > previous + 5.0 {
        // Scrolling down -> slide header up
        header_hidden.set(true);
    } else if current < previous - 5.0 {
        // Scrolling up -> slide header back down
        header_hidden.set(false);
    }

    last_scroll_top.set(current);
    };
    // END Track Scrolling State

    view! {
        <I18nProvider>
            <OrbitalThemeProvider theme=theme>
                <Suspense fallback=move || view! { <div class="orbital-skeleton">"Restoring session..."</div> }>
                    {move || {
                        let auth = auth.clone();
                        match session_resource.get() {
                            Some(Ok(Some(user))) => {
                                auth.session().set(AuthSession::Authenticated(user));
                            }
                            Some(Ok(None)) | Some(Err(_)) => {
                                auth.session().set(AuthSession::default());
                            }
                            None => {}
                        }

                        view! {
                            <Router>
                                <div style="display: flex; flex-direction: column; height: 100vh; overflow: hidden;">
                                    <DashboardChrome auth=auth theme=theme />
                                    <main style="flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; padding: 24px;">
                                        // <div class="app-header-wrapper" class:header-hidden=move || header_hidden.get() >
                                        //     <DashboardChrome auth=auth theme=theme />
                                        // </div>
                                        <div style="flex: 1; padding: 24px;">
                                            <Routes fallback=|| view! { <p>"Not found"</p> }>
                                                <Route path=StaticSegment("") view=HomePage/>
                                                <ParentRoute path=StaticSegment("blog") view=leptos_router::nested_router::Outlet>
                                                    <Route path=StaticSegment("") view=BlogIndex/>
                                                </ParentRoute>
                                                <ParentRoute path=StaticSegment("auth") view=leptos_router::nested_router::Outlet>
                                                    <Route path=StaticSegment("signin") view=crate::pages::login::LoginPage/>
                                                    // <Route path=StaticSegment("signup") view=crate::pages::signup::SignupPage/>
                                                </ParentRoute>
                                                <Route path=StaticSegment("status") view=crate::pages::status::Status/>
                                                <Route path=StaticSegment("dashboard") view=ProtectedDashboard/>
                                                <Route path=StaticSegment("user_prefs") view=crate::pages::user_prefs::UserPrefs/>
                                                // <Route path=StaticSegment("config") view=ProtectedSiteConfig/>

                                                <ParentRoute path=StaticSegment("servers") view=GameServersSubShell>
                                                    <Route path=StaticSegment("") view=ProtectedSiteConfig/>
                                                    <Route path=StaticSegment("console") view=ProtectedSiteConfig/>
                                                    <Route path=StaticSegment("players") view=ProtectedSiteConfig/>
                                                </ParentRoute>

                                                // 2. Server Settings Sub-Shell (Role-Gated)
                                                <ParentRoute path=StaticSegment("config") view=ServerSettingsShell>
                                                    <Route path=StaticSegment("") view=SiteConfigurationOverview/>
                                                    <Route path=StaticSegment("general") view=ProtectedSiteConfig/>
                                                    <Route path=StaticSegment("instance") view=ProtectedSiteConfig/>
                                                    <Route path=StaticSegment("appearance") view=SiteConfigurationAppearance/>
                                                    <Route path=StaticSegment("secrets") view=SiteConfigurationSecrets/>
                                                    // <Route path=StaticSegment("") view=crate::pages::site_config::SiteConfigPage/>
                                                    <Route path=StaticSegment("webhooks") view=UserPrefs/>
                                                </ParentRoute>

                                                // 3. User Settings Sub-Shell
                                                <ParentRoute path=StaticSegment("settings") view=UserSettingsShell>
                                                    <Route path=StaticSegment("") view=UserPrefs/>
                                                    <Route path=StaticSegment("security") view=UserPrefs/>
                                                </ParentRoute>

                                                <ParentRoute path=StaticSegment("user") view=UserSettingsShell>
                                                    <Route path=StaticSegment("") view=UserPrefs/>
                                                    <ParentRoute path=StaticSegment("prefs") view=leptos_router::nested_router::Outlet>
                                                        <Route path=StaticSegment("") view=UserPrefs/>
                                                        <Route path=StaticSegment("account") view=UserPrefs/>
                                                        <Route path=StaticSegment("appearance") view=UserPrefsAppearancePage/>
                                                    </ParentRoute>
                                                </ParentRoute>
                                            </Routes>
                                        </div>
                                        <AppFooter>
                                            <a href="/privacy">"Privacy"</a>
                                            <a href="/terms">"Terms"</a>
                                            <a href="/status">"System Status"</a>
                                        </AppFooter>
                                    </main>
                                </div>
                            </Router>
                        }
                    }}
                </Suspense>
            </OrbitalThemeProvider>
        </I18nProvider>
    }
}

#[derive(Clone, Copy)]
pub struct AppBarTitle(pub RwSignal<String>);

impl AppBarTitle {
    pub fn set(&self, title: impl Into<Signal<String>> + 'static) {
        let sig = title.into();
        self.0.set(sig.get_untracked());

        #[cfg(not(feature = "ssr"))]
        {
            let target = self.0;
            Effect::new(move |_| {
                target.set(sig.get());
            });
        }
    }
}

pub fn use_page_title(title: impl Into<Signal<String>> + 'static) {
    if let Some(ctx) = use_context::<AppBarTitle>() {
        ctx.set(title);
    }
}

#[component]
fn DashboardChrome(auth: orbital::AuthContext, theme: RwSignal<Theme>) -> impl IntoView {
    let session = auth.session();

    use crate::components::nav_components::{CollapsibleSlot, HamburgerButton, NavMenu};
    use crate::components::nav_state::AppNavProvider;
    use components::density_switcher::DensitySwitcher;
    use components::language_switcher::LanguageSwitcher;
    use components::theme_switcher::ThemeSwitcher;
    use components::user_menu::UserMenu;
    use components::nav_items::build_nav_items;
    use std::option::Option::{None, Some};

    let default_title = move_tr!("nav-dashboard");
    let title_signal = RwSignal::new(default_title.get_untracked());
    provide_context(AppBarTitle(title_signal));

    let notifications = RwSignal::new(vec![
        NotificationEntry {
            id: "1".into(),
            category: NotificationCategory::Security,
            severity: NotificationSeverity::High,
            text: "New public HMAC key added to Site Configuration by Admin.".into(),
            unread: true,
            href: Some("/config".into())
        },
        NotificationEntry {
            id: "2".into(),
            category: NotificationCategory::System,
            severity: NotificationSeverity::Information,
            text: "Database backup completed successfully across all nodes.".into(),
            unread: true,
            href: Some("/config".into())
        },
        NotificationEntry {
            id: "3".into(),
            category: NotificationCategory::Security,
            severity: NotificationSeverity::High,
            text: "New public HMAC key added to Site Configuration by Admin.".into(),
            unread: true,
            href: Some("/config".into())
        },
        NotificationEntry {
            id: "4".into(),
            category: NotificationCategory::System,
            severity: NotificationSeverity::Information,
            text: "Database backup completed successfully across all nodes.".into(),
            unread: true,
            href: Some("/config".into())
        },
        NotificationEntry {
            id: "5".into(),
            category: NotificationCategory::Security,
            severity: NotificationSeverity::High,
            text: "New public HMAC key added to Site Configuration by Admin.".into(),
            unread: true,
            href: Some("/config".into())
        },
        NotificationEntry {
            id: "6".into(),
            category: NotificationCategory::System,
            severity: NotificationSeverity::Information,
            text: "Database backup completed successfully across all nodes.".into(),
            unread: true,
            href: Some("/config".into())
        },
    ]);

    let messages = RwSignal::new(vec![
        MessageEntry {
            id: "m1".into(),
            category: MessageCategory::System,
            severity: MessageSeverity::High,
            subject: "Welcome to the dashboard".into(),
            excerpt: "Your account permissions and workspace settings are ready.".into(),
            unread: true,
            href: Some("/dashboard".into()),
        },
        MessageEntry {
            id: "m2".into(),
            category: MessageCategory::User,
            severity: MessageSeverity::High,
            subject: "HMAC key rotation schedule".into(),
            excerpt: "Can we rotate the staging webhook public key this Friday?".into(),
            unread: true,
            href: Some("/config".into()),
        },
        MessageEntry {
            id: "m3".into(),
            category: MessageCategory::System,
            severity: MessageSeverity::High,
            subject: "Welcome to the dashboard".into(),
            excerpt: "Your account permissions and workspace settings are ready.".into(),
            unread: true,
            href: Some("/dashboard".into()),
        },
        MessageEntry {
            id: "m4".into(),
            category: MessageCategory::User,
            severity: MessageSeverity::High,
            subject: "HMAC key rotation schedule".into(),
            excerpt: "Can we rotate the staging webhook public key this Friday?".into(),
            unread: true,
            href: Some("/config".into()),
        },
        MessageEntry {
            id: "m5".into(),
            category: MessageCategory::System,
            severity: MessageSeverity::High,
            subject: "Welcome to the dashboard".into(),
            excerpt: "Your account permissions and workspace settings are ready.".into(),
            unread: true,
            href: Some("/dashboard".into()),
        },
        MessageEntry {
            id: "m6".into(),
            category: MessageCategory::User,
            severity: MessageSeverity::High,
            subject: "HMAC key rotation schedule".into(),
            excerpt: "Can we rotate the staging webhook public key this Friday?".into(),
            unread: true,
            href: Some("/config".into()),
        },
    ]);

    view! {
        <AppNavProvider items=build_nav_items()>
            <AppBar position=AppBarPosition::Sticky>
                <AppBarMaterial
                    variant=MaterialVariant::Frost
                    elevation=MaterialElevation::Flat
                    corners=MaterialCorners::Square
                    slot
                />
                <AppBarLeading slot>
                    <Flex align=FlexAlign::Center gap=FlexGap::Small>
                        <HamburgerButton
                            collapsed_actions=std::sync::Arc::new(move || {
                                view! {
                                    <ThemeSwitcher theme=theme />
                                    <DensitySwitcher density=theme />
                                    <LanguageSwitcher />
                                }
                                .into_any()
                            })
                        />
                        <a href="/" style="height: 35px; width: 35px;">
                            <img src="/images/glyph.png" alt="glyph.png" style="height: 35px; width: 35px;" height="35px" width="35px"/>
                        </a>
                        <a href="/">
                            <Title3>{move || title_signal.get()}</Title3>
                        </a>
                        <NavMenu />
                    </Flex>
                </AppBarLeading>
                <AppBarTrailing slot>
                    <Flex align=FlexAlign::Center gap=FlexGap::Small>
                        <CollapsibleSlot>
                            <div style="display: flex; gap: 12px; align-items: center;">
                                <ThemeSwitcher theme=theme />
                                <MessageMenu messages=messages />
                                <NotificationMenu notifications=notifications />
                            </div>
                        </CollapsibleSlot>
                        <UserMenu />
                    </Flex>
                </AppBarTrailing>
            </AppBar>
        </AppNavProvider>
    }
}

#[component]
fn AuthControls(auth: orbital::AuthContext, session: RwSignal<AuthSession>) -> impl IntoView {
    use crate::components::auth_guard::RequireRole;
    use crate::entities::user::Role;
    view! {
        {move || match session.get() {
            AuthSession::Anonymous(_) => view! {
                <div data-testid="sign-in">
                    <Button
                        appearance=ButtonAppearance::Primary
                        on_click=Callback::new({
                            let auth = auth.clone();
                            move |_| {
                                auth.session().set(AuthSession::Authenticated(AuthenticatedUser {
                                    user_id: "demo-user".into(),
                                    email: Some("demo@example.com".into()),
                                    display_name: Some("Demo User".into()),
                                    avatar_url: None,
                                    roles: vec!["member".into()],
                                    email_verified: true,
                                }));
                                auth.trigger_refresh();
                            }
                        })
                    >
                        "Sign in"
                    </Button>
                </div>
            }.into_any(),
            AuthSession::Authenticated(user) => {
                let label = user
                    .display_name
                    .clone()
                    .unwrap_or_else(|| user.user_id.clone());
                view! {
                    <div style="display: flex; gap: 12px; align-items: center;">
                        <span data-testid="signed-in-as">{format!("Signed in as {label}")}</span>
                        <div data-testid="sign-out">
                            <Button
                                appearance=ButtonAppearance::Secondary
                                on_click=Callback::new({
                                    let auth = auth.clone();
                                    move |_| {
                                        auth.session().set(AuthSession::default());
                                        auth.trigger_refresh();
                                    }
                                })
                            >
                                "Sign out"
                            </Button>
                        </div>
                    </div>
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div data-testid="home-card">
            <Card>
                <CardHeader>
                    <Title3>"Public home"</Title3>
                    <CardHeaderDescription slot>
                        "Open /dashboard while signed out to see RequireAuthenticated. Sign in, then revisit."
                    </CardHeaderDescription>
                </CardHeader>
                <CardContent>
                    <a href="/dashboard" data-testid="goto-dashboard">"Go to protected dashboard →"</a>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
fn ProtectedDashboard() -> impl IntoView {
    use components::status_backend::StatusBackend;
    view! {
        <RequireAuthenticated>
            <div data-testid="dashboard-card">
                <StatusBackend />
                <Card>
                    <CardHeader>
                        <Title3>"Protected dashboard"</Title3>
                        <CardHeaderDescription slot>
                            "Visible only when AuthSession::Authenticated. Theme/density prefs persist in localStorage."
                        </CardHeaderDescription>
                    </CardHeader>
                    <CardContent>
                        <Subtitle1>"Welcome — auth gate passed."</Subtitle1>
                        <PrefsSummary />
                    </CardContent>
                </Card>
            </div>
        </RequireAuthenticated>
    }
}

#[component]
fn PrefsSummary() -> impl IntoView {
    let theme = Theme::use_rw_theme();
    view! {
        <p data-testid="prefs-summary">
            {move || {
                let prefs = ThemePrefs::from_theme(&theme.get());
                let mode = match prefs.mode {
                    ThemeModeWire::Light => "light",
                    ThemeModeWire::Dark => "dark",
                };
                let density = match prefs.density {
                    DensityWire::Compact => "compact",
                    DensityWire::Default => "default",
                    DensityWire::Spacious => "spacious",
                };
                format!("Theme: {mode} · Density: {density}")
            }}
        </p>
    }
}
