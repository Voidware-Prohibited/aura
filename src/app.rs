//! Dashboard shell with auth gates and theme/density controls.

use leptos::prelude::*;
use leptos_fluent::{leptos_fluent, move_tr, tr, I18n};
use leptos_meta::*;
use leptos_router::components::{Route, Router, Routes};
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
use crate::components::nav_state::MenuNode;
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

/// Root: auth context + theme provider + routes.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    use crate::components::footer::AppFooter;

    let auth = provide_auth_context(AuthSession::default());
    let _auth_resource = init_auth_resource(auth.clone());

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

    let prefs = load_prefs();
    let theme = RwSignal::new(prefs.to_theme());

    persist_theme_effect(theme);

    view! {
        <I18nProvider>
            <OrbitalThemeProvider theme=theme>
                <Router>
                    <DashboardChrome auth=auth theme=theme />
                    <main style="padding: 24px; max-width: 720px; margin: 0 auto;">
                        <Routes fallback=|| view! { <p>"Not found"</p> }>
                            <Route path=StaticSegment("") view=HomePage/>
                            <Route path=StaticSegment("dashboard") view=ProtectedDashboard/>
                            <Route path=StaticSegment("config") view=crate::pages::site_config::SiteConfigPage/>
                        </Routes>
                    </main>
                    <AppFooter>
                        <a href="/privacy">"Privacy"</a>
                        <a href="/terms">"Terms"</a>
                        <a href="/status">"System Status"</a>
                    </AppFooter>
                </Router>
            </OrbitalThemeProvider>
        </I18nProvider>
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
                            <Title3>{move_tr!("dashboard-title")}</Title3>
                        </a>
                        <NavMenu />
                    </Flex>
                </AppBarLeading>
                <AppBarTrailing slot>
                    <Flex align=FlexAlign::Center gap=FlexGap::Small>
                        <CollapsibleSlot>
                            <div style="display: flex; gap: 12px; align-items: center;">
                                <ThemeSwitcher theme=theme />
                                <DensitySwitcher density=theme />
                                <LanguageSwitcher />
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
