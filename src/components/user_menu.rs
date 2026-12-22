use leptos::prelude::*;
use orbital::components::{Avatar, AvatarColor, AvatarConfig, Button, ButtonAppearance, ButtonSize, Divider, Flex, FlexGap, Icon, IdentityCard, Menu, MenuItem, MenuPosition, MenuTrigger, Persona, PersonaConfig, PersonaSecondaryText, PresenceBadge, PresenceStatus};
use orbital::{AuthContext, AuthSession, AuthenticatedUser};

#[component]
pub fn UserMenu() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    view! {
        {move || match session.get() {
            AuthSession::Anonymous(_) => {
                let auth_login = auth.clone();
                view! {
                    <div data-testid="sign-in">
                        <Button
                            appearance=ButtonAppearance::Primary
                            on_click=Callback::new(move |_| {
                                auth_login.session().set(AuthSession::Authenticated(AuthenticatedUser {
                                    user_id: "demo-user".into(),
                                    email: Some("demo@example.com".into()),
                                    display_name: Some("Demo User".into()),
                                    avatar_url: None,
                                    roles: vec!["member".into()],
                                    email_verified: true,
                                }));
                                auth_login.trigger_refresh();
                            })
                        >
                            "Sign in"
                        </Button>
                    </div>
                }
                .into_any()
            }

            AuthSession::Authenticated(user) => {
                let auth_logout = auth.clone();
                let name = user
                    .display_name
                    .clone()
                    .unwrap_or_else(|| user.user_id.clone());
                let role = user
                    .roles
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Member".to_string());

                view! {
                    <div data-testid="user-persona-menu">
                        <Menu
                            position=MenuPosition::BottomEnd
                            on_select=move |val: String| {
                                if val == "logout" {
                                    auth_logout.session().set(AuthSession::default());
                                    auth_logout.trigger_refresh();
                                }
                            }
                        >
                            <MenuTrigger slot>
                                <Button
                                    appearance=ButtonAppearance::Subtle class="aura-user-menu-button"
                                    attr:aria-label="User account menu"
                                >
                                    <div data-testid="presence-badge-avatar">
                                        <PresenceBadge status=PresenceStatus::Available>
                                            <Avatar config=AvatarConfig::image("https://i.pravatar.cc/150?img=25", "Jane Doe") />
                                        </PresenceBadge>
                                    </div>
                                </Button>
                            </MenuTrigger>

                            <div data-testid="icon-color-neutral" style="display: flex; min-width: 200px; align-items: center; gap: 16px; margin: 16px 16px 4px 16px;">
                                <div style="width: 100%">
                                    <IdentityCard
                                        embedded=true
                                        name="Jane Doe"
                                        title="Jane Doe"
                                        subtitle="Admin"
                                        avatar_size=32
                                    />
                                </div>
                                <Button icon=icondata::ChSwapHorizontal appearance=ButtonAppearance::Subtle />
                            </div>
                            <Button appearance=ButtonAppearance::Subtle size=ButtonSize::Small>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <span data-testid="status-message-emoji">"🎮"</span>
                                    <span data-testid="status-message">"Status Message"</span>
                                </div>
                            </Button>
                            <Divider />
                            <MenuItem value="user_profile".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::AiUserOutlined />
                                    <a href="/user/">"Profile"</a>
                                </div>
                            </MenuItem>
                             <MenuItem value="user_favorites".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::AiHeartOutlined />
                                    <a href="/user/favorites">"Favorites"</a>
                                </div>
                            </MenuItem>
                            <MenuItem value="user_organizations".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::OcOrganizationLg />
                                    <a href="/user/organizations">"Organizations"</a>
                                </div>
                            </MenuItem>
                            <MenuItem value="user_teams".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::AiTeamOutlined />
                                    <a href="/user/teams">"Teams"</a>
                                </div>
                            </MenuItem>
                            <Divider />
                            <MenuItem value="user_prefs".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::LuSettings2 />
                                    <a href="/user/prefs">"Preferences"</a>
                                </div>
                            </MenuItem>
                            <MenuItem value="user_appearance".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::FaPaintbrushSolid />
                                    <a href="/user/prefs/appearance">"Appearance"</a>
                                </div>
                            </MenuItem>
                            <MenuItem value="user_accessibility".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::BsUniversalAccessCircle />
                                    <a href="/user/prefs/accessibility">"Accessibility"</a>
                                </div>
                            </MenuItem>
                            <Divider />
                            <MenuItem value="logout".to_string()>
                                <div data-testid="icon-color-neutral" style="display: flex; align-items: center; gap: 8px;">
                                    <Icon icon=icondata::FiLogOut />
                                    <span data-testid="sign-out">"Sign out"</span>
                                </div>
                            </MenuItem>
                        </Menu>
                    </div>
                }
                .into_any()
            }
        }}
    }
}
