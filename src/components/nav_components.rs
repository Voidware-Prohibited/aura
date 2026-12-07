use leptos::prelude::*;
use leptos_fluent::I18n;
use leptos_router::hooks::use_navigate;
use orbital::components::{
    Button, ButtonAppearance, Divider, Menu, MenuItem, MenuPosition, MenuTrigger, Toolbar,
};
use super::nav_state::{AppNavState, MenuNode};

/// 1. Independent Hamburger Button + Vertical Popout Drawer (Place left of Title in AppBarLeading)
#[component]
pub fn HamburgerButton(
    #[prop(optional)] collapsed_actions: Option<ChildrenFn>,
) -> AnyView {
    let nav = expect_context::<AppNavState>();
    let i18n = expect_context::<I18n>();

    view! {
        <div class="orb-nav-mobile-only orb-hamburger-wrapper">
            <Button
                appearance=ButtonAppearance::Subtle class="aura-hamburger-button"
                attr:aria-label=move || i18n.tr("nav-open-menu")
                on:click=move |_| nav.is_open.update(|open| *open = !*open)
            >
                "☰"
            </Button>

            <Show when=move || nav.is_open.get()>
                <div class="orb-hamburger-dropdown" role="menu">
                    <div class="orb-hamburger-list">
                        {move || {
                            nav.visible_items
                                .get()
                                .into_iter()
                                .map(|node| {
                                    view! {
                                        <MobileNodeItem
                                            node=node
                                            on_close=move || nav.is_open.set(false)
                                        />
                                    }
                                })
                                .collect_view()
                        }}
                    </div>

                    {collapsed_actions.as_ref().map(|actions| {
                        view! {
                            <Divider />
                            <div class="orb-hamburger-collapsed-actions">
                                {actions()}
                            </div>
                        }
                    })}
                </div>
            </Show>
        </div>
    }
        .into_any()
}

/// 2. Independent Horizontal Multilevel Menu (Place in the middle of AppBar)
#[component]
pub fn NavMenu() -> AnyView {
    let nav = expect_context::<AppNavState>();

    view! {
        <nav class="orb-nav-desktop-only orb-horizontal-nav" aria-label="Main navigation">
            <Toolbar>
                {move || {
                    nav.visible_items
                        .get()
                        .into_iter()
                        .map(|node| view! { <DesktopNodeItem node=node /> })
                        .collect_view()
                }}
            </Toolbar>
        </nav>
    }
        .into_any()
}

/// 3. Wrapper for trailing controls that should collapse into the hamburger menu on mobile
#[component]
pub fn CollapsibleSlot(children: Children) -> AnyView {
    view! {
        <div class="orb-nav-desktop-only">
            {children()}
        </div>
    }
        .into_any()
}

// --- Internal Recursive Renderers ---

#[component]
fn DesktopNodeItem(node: MenuNode) -> AnyView {
    let navigate = use_navigate();
    let i18n = expect_context::<I18n>();
    let key = node.label_key;

    if node.children.is_empty() {
        view! {
            <a class="orb-nav-top-link" href=node.href.unwrap_or("#")>
                {move || i18n.tr(key)}
            </a>
        }
            .into_any()
    } else {
        view! {
            <Menu
                position=MenuPosition::BottomStart
                on_select=move |val: String| {
                    if val.starts_with('/') {
                        navigate(&val, Default::default());
                    }
                }
            >
                <MenuTrigger slot>
                    <Button appearance=ButtonAppearance::Subtle>
                        {move || format!("{} ▾", i18n.tr(key))}
                    </Button>
                </MenuTrigger>
                {node.children.into_iter().map(|child| {
                    view! { <SubmenuLeafOrBranch node=child on_close=|| {} /> }
                }).collect_view()}
            </Menu>
        }
            .into_any()
    }
}

#[component]
fn MobileNodeItem(
    node: MenuNode,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> AnyView {
    let navigate = use_navigate();
    let i18n = expect_context::<I18n>();
    let key = node.label_key;

    if node.children.is_empty() {
        view! {
            <a
                class="orb-hamburger-link"
                href=node.href.unwrap_or("#")
                on:click=move |_| on_close()
            >
                {move || i18n.tr(key)}
            </a>
        }
            .into_any()
    } else {
        view! {
            <Menu
                position=MenuPosition::RightStart
                on_select=move |val: String| {
                    on_close();
                    if val.starts_with('/') {
                        navigate(&val, Default::default());
                    }
                }
            >
                <MenuTrigger slot>
                    <button type="button" class="orb-hamburger-link">
                        <span>{move || i18n.tr(key)}</span>
                        <span aria-hidden="true">"▸"</span>
                    </button>
                </MenuTrigger>
                {node.children.into_iter().map(|child| {
                    view! { <SubmenuLeafOrBranch node=child on_close=on_close /> }
                }).collect_view()}
            </Menu>
        }
            .into_any()
    }
}

#[component]
fn SubmenuLeafOrBranch(
    node: MenuNode,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> AnyView {
    let navigate = use_navigate();
    let i18n = expect_context::<I18n>();
    let key = node.label_key;
    let val = node.href.unwrap_or(key).to_string();

    if node.children.is_empty() {
        view! {
            <MenuItem value=val>
                {move || i18n.tr(key)}
            </MenuItem>
        }
            .into_any()
    } else {
        view! {
            <Menu
                position=MenuPosition::RightStart
                on_select=move |selected: String| {
                    on_close();
                    if selected.starts_with('/') {
                        navigate(&selected, Default::default());
                    }
                }
            >
                <MenuTrigger slot>
                    <MenuItem value=val>
                        {move || format!("{} ▸", i18n.tr(key))}
                    </MenuItem>
                </MenuTrigger>
                {node.children.into_iter().map(|child| {
                    view! { <SubmenuLeafOrBranch node=child on_close=on_close /> }
                }).collect_view()}
            </Menu>
        }
            .into_any()
    }
}
