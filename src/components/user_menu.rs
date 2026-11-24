use leptos::prelude::*;
use orbital::components::{
    Button, ButtonAppearance, Menu, MenuItem, MenuPosition, MenuTrigger, Persona, PersonaConfig, PersonaSecondaryText
};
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
                                    appearance=ButtonAppearance::Subtle
                                    attr:aria-label="User account menu"
                                >
                                    <Persona config=PersonaConfig::named(name)>
                                         <PersonaSecondaryText slot>role</PersonaSecondaryText>
                                     </Persona>
                                </Button>
                            </MenuTrigger>

                            <MenuItem value="logout".to_string()>
                                <span data-testid="sign-out">"Log out"</span>
                            </MenuItem>
                        </Menu>
                    </div>
                }
                .into_any()
            }
        }}
    }
}
