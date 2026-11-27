use crate::server::auth::{
    check_bootstrap_status, claim_initial_admin, login_with_password, ClaimInitialAdmin,
    LoginWithPassword,
};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use orbital::components::{Button, ButtonAppearance, Card, CardContent, CardHeader, CardHeaderDescription, Divider, Field, Icon, Title3};
use orbital::{AuthContext, AuthSession};

#[component]
pub fn LoginPage() -> AnyView {
    let auth = expect_context::<AuthContext>();
    let navigate = use_navigate();

    let bootstrap_resource = Resource::new(|| (), |_| check_bootstrap_status());

    let setup_token = RwSignal::new(String::new());
    let admin_email = RwSignal::new(String::new());
    let admin_name = RwSignal::new(String::new());
    let admin_password = RwSignal::new(String::new());

    let username = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);

    let claim_action = ServerAction::<ClaimInitialAdmin>::new();
    let login_action = ServerAction::<LoginWithPassword>::new();

    let auth_claim = auth.clone();
    let navigate_claim = navigate.clone();

    Effect::new(move |_| {
        if let Some(result) = claim_action.value().get() {
            match result {
                Ok(res) => {
                    error_msg.set(None);
                    auth_claim.session().set(AuthSession::Authenticated(res.user));
                    navigate_claim("/dashboard", Default::default());
                }
                Err(err) => error_msg.set(Some(err.to_string())),
            }
        }
    });

    Effect::new(move |_| {
        if let Some(result) = login_action.value().get() {
            match result {
                Ok(res) => {
                    error_msg.set(None);
                    auth.session().set(AuthSession::Authenticated(res.user));
                    navigate("/dashboard", Default::default());
                }
                Err(err) => error_msg.set(Some(err.to_string())),
            }
        }
    });

    view! {
        <div style="max-width: 440px; margin: 40px auto;">
            <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading login..."</div> }>
                {move || {
                    let needs_setup = matches!(bootstrap_resource.get(), Some(Ok(true)));

                    if needs_setup {
                        let on_claim = move |ev: leptos::ev::SubmitEvent| {
                            ev.prevent_default();
                            error_msg.set(None);
                            claim_action.dispatch(ClaimInitialAdmin {
                                setup_token: setup_token.get(),
                                email: admin_email.get(),
                                display_name: admin_name.get(),
                                password: admin_password.get(),
                            });
                        };

                        view! {
                            <Card>
                                <CardHeader>
                                    <Title3>"Initial Admin Setup"</Title3>
                                    <CardHeaderDescription slot>
                                        "Paste the 48-character Setup Token printed in your server terminal to create the primary Admin account."
                                    </CardHeaderDescription>
                                </CardHeader>
                                <CardContent>
                                    <form on:submit=on_claim style="display: flex; flex-direction: column; gap: 12px;">
                                        {move || error_msg.get().map(|msg| view! {
                                            <div style="padding: 10px 12px; border-radius: 6px; background: rgba(220, 38, 38, 0.12); color: #ef4444; font-size: 0.85rem;">
                                                {msg}
                                            </div>
                                        })}

                                        <Field label="Terminal Setup Token">
                                            <input
                                                type="text"
                                                class="orbital-input"
                                                prop:value=move || setup_token.get()
                                                on:input=move |ev| setup_token.set(event_target_value(&ev))
                                                placeholder="Paste token from stdout"
                                            />
                                        </Field>

                                        <Field label="Admin Email">
                                            <input
                                                type="email"
                                                class="orbital-input"
                                                prop:value=move || admin_email.get()
                                                on:input=move |ev| admin_email.set(event_target_value(&ev))
                                                placeholder="admin@yourdomain.com"
                                            />
                                        </Field>

                                        <Field label="Display Name">
                                            <input
                                                type="text"
                                                class="orbital-input"
                                                prop:value=move || admin_name.get()
                                                on:input=move |ev| admin_name.set(event_target_value(&ev))
                                                placeholder="Server Admin"
                                            />
                                        </Field>

                                        <Field label="Admin Password (min 12 chars)">
                                            <input
                                                type="password"
                                                class="orbital-input"
                                                prop:value=move || admin_password.get()
                                                on:input=move |ev| admin_password.set(event_target_value(&ev))
                                                placeholder="••••••••••••"
                                            />
                                        </Field>

                                        <Button appearance=ButtonAppearance::Primary>
                                            {move || if claim_action.pending().get() { "Creating Admin..." } else { "Claim Admin Account" }}
                                        </Button>
                                    </form>
                                </CardContent>
                            </Card>
                        }.into_any()
                    } else {
                        let on_submit = move |ev: leptos::ev::SubmitEvent| {
                            ev.prevent_default();
                            error_msg.set(None);
                            login_action.dispatch(LoginWithPassword {
                                username_or_email: username.get(),
                                password: password.get(),
                            });
                        };

                        view! {
                            <Card>
                                <CardHeader>
                                    <Title3>"Sign in to your account"</Title3>
                                    <CardHeaderDescription slot>
                                        "Choose an OAuth provider or sign in with your email and password."
                                    </CardHeaderDescription>
                                </CardHeader>
                                <CardContent>
                                    <div style="display: flex; flex-direction: column; gap: 16px;">
                                        <div style="display: flex; flex-direction: column; gap: 10px;">
                                            <a href="/auth/discord" rel="external" style="text-decoration: none; display: block;">
                                                <Button appearance=ButtonAppearance::Primary>
                                                    <span style="display: inline-flex; align-items: center; justify-content: center; gap: 8px; width: 100%;">
                                                        <Icon icon=icondata::BiDiscordAlt width="18px" height="18px" />
                                                        <span>"Continue with Discord"</span>
                                                    </span>
                                                </Button>
                                            </a>
                                            <a href="/auth/x" rel="external" style="text-decoration: none; display: block;">
                                                <Button appearance=ButtonAppearance::Secondary>
                                                    <span style="display: inline-flex; align-items: center; justify-content: center; gap: 8px; width: 100%;">
                                                        <Icon icon=icondata::AiTwitterOutlined width="18px" height="18px" />
                                                        <span>"Continue with X (Twitter)"</span>
                                                    </span>
                                                </Button>
                                            </a>
                                        </div>

                                        <Divider />

                                        <form on:submit=on_submit style="display: flex; flex-direction: column; gap: 12px;">
                                            {move || error_msg.get().map(|msg| view! {
                                                <div style="padding: 10px 12px; border-radius: 6px; background: rgba(220, 38, 38, 0.12); color: #ef4444; font-size: 0.85rem;">
                                                    {msg}
                                                </div>
                                            })}

                                            <Field label="Email">
                                                <input
                                                    type="email"
                                                    class="orbital-input"
                                                    prop:value=move || username.get()
                                                    on:input=move |ev| username.set(event_target_value(&ev))
                                                    placeholder="admin@yourdomain.com"
                                                />
                                            </Field>

                                            <Field label="Password">
                                                <input
                                                    type="password"
                                                    class="orbital-input"
                                                    prop:value=move || password.get()
                                                    on:input=move |ev| password.set(event_target_value(&ev))
                                                    placeholder="••••••••"
                                                />
                                            </Field>

                                            <Button appearance=ButtonAppearance::Primary>
                                                {move || if login_action.pending().get() { "Signing in..." } else { "Sign in" }}
                                            </Button>
                                        </form>
                                    </div>
                                </CardContent>
                            </Card>
                        }.into_any()
                    }
                }}
            </Suspense>
        </div>
    }
        .into_any()
}
