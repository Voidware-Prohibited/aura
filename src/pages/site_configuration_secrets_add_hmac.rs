use leptos::attr::value;
use crate::server::site_config::{get_site_config, AddBackendHmacKey, AddHmacKey, HmacKeyItem, SiteConfigDto};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, Divider, Field, Input, InputAppearance, InputBind, InputRule, Material, MaterialElevation, MaterialVariant, Select, SelectAppearance, SelectBind, Text, TextTag, TextWeight};

use crate::app::{use_app_bar_section, use_page_title};

#[component]
pub fn AddHmac() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let session_resource = Resource::new(|| (), |_| crate::server::auth::get_current_session());
    let initialized = RwSignal::new(false);

    // Hydrate local form signals once initial DB config loads
    Effect::new(move |_| {
        if let Some(Ok(cfg)) = config_resource.get() {
            if !initialized.get_untracked() {
                // some_value.set(cfg.site_name);
                initialized.set(true);
            }
        }
    });

    let label = RwSignal::new(String::new());
    let public_key = RwSignal::new(String::new());
    let added_on = RwSignal::new(String::new());
    let added_by = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let validation_error = RwSignal::new(Option::<String>::None);
    let success_message = RwSignal::new(Option::<String>::None);
    let is_validated = RwSignal::new(false);

    // ServerAction switched to AddHmacKey for validation only
    let validate_action = ServerAction::<AddHmacKey>::new();
    let pending = validate_action.pending();

    // Handle validation response from AddHmacKey
    Effect::new(move |_| {
        if let Some(res) = validate_action.value().get() {
            match res {
                Ok(_) => {
                    validation_error.set(None);
                    is_validated.set(true);
                    success_message.set(Some("HMAC key configuration is valid.".to_string()));
                }
                Err(err) => {
                    is_validated.set(false);
                    success_message.set(None);
                    validation_error.set(Some(err.to_string()));
                }
            }
        }
    });

    // Reset validated state whenever key inputs change
    Effect::new(move |_| {
        let _ = (label.get(), public_key.get());
        is_validated.set(false);
        success_message.set(None);
    });

    let handle_validate = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        validation_error.set(None);
        success_message.set(None);
        is_validated.set(false);

        let label_val = label.get().trim().to_string();
        let pub_key_val = public_key.get().trim().to_string();
        let added_on_val = added_on.get().trim().to_string();
        let added_by_val = added_by.get().trim().to_string();
        let note_val = note.get().trim().to_string();

        if label_val.is_empty() {
            validation_error.set(Some("Label is required.".to_string()));
            return;
        }
        if pub_key_val.is_empty() {
            validation_error.set(Some("Public key is required.".to_string()));
            return;
        }

        // Dispatch AddHmacKey to validate inputs against the server
        // (Adjust field names to match your exact #[server] AddHmacKey signature)
        validate_action.dispatch(AddHmacKey {
            caller_email: caller_email(),
            label: label_val,
            public_key: pub_key_val,
            added_by: added_by_val,
            note: note_val,
            added_on: added_on_val,
        });
    };

    let status_banner = move || {
        if let Some(err_msg) = validation_error.get() {
            Some(
                view! {
                    <div style="padding: 0.75rem; border-radius: 6px; border: 1px solid var(--orb-color-danger, #dc2626); color: var(--orb-color-danger, #dc2626);">
                        <Text tag=TextTag::P>{err_msg}</Text>
                    </div>
                }
                    .into_any(),
            )
        } else if let Some(ok_msg) = success_message.get() {
            Some(
                view! {
                    <div style="padding: 0.75rem; border-radius: 6px; border: 1px solid var(--orb-color-success, #16a34a); color: var(--orb-color-success, #16a34a);">
                        <Text tag=TextTag::P>{ok_msg}</Text>
                    </div>
                }
                    .into_any(),
            )
        } else {
            None
        }
    };



    let value = RwSignal::new(String::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match session_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }
                .into_any(),
                Some(Ok(Some(user))) => match user.email {
                    Some(email) => view! {
                        <AddHmacKeyFormView caller_email=email />
                    }
                    .into_any(),
                    None => view! {
                        <div class="orbital-alert orbital-alert-error">
                            "Unauthorized: Account has no email address associated."
                        </div>
                    }
                    .into_any(),
                },
                Some(Ok(None)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        "Unauthorized: Please sign in."
                    </div>
                }
                .into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
        .into_any()
}

#[component]
fn AddHmacKeyFormView(caller_email: String) -> impl IntoView {
    let label = RwSignal::new(String::new());
    let public_key = RwSignal::new(String::new());
    let added_on = RwSignal::new(String::new());
    let added_by = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let validation_error = RwSignal::new(Option::<String>::None);
    let success_message = RwSignal::new(Option::<String>::None);

    let add_action = ServerAction::<AddHmacKey>::new();
    let pending = add_action.pending();
    let navigate = use_navigate();
    let success_navigate = use_navigate();

    let value = RwSignal::new(String::new());
    let label_value = RwSignal::new(String::new());
    let key_value = RwSignal::new(String::new());
    let exp_value = RwSignal::new(String::new());
    let note_value = RwSignal::new(String::new());
    let required = Signal::from(true);

    Effect::new(move |_| {
        if let Some(res) = add_action.value().get() {
            match res {
                Ok(created_key) => {
                    label.set(String::new());
                    public_key.set(String::new());
                    validation_error.set(None);
                    success_message.set(Some(format!(
                        "Saved HMAC key '{}' ({}).",
                        created_key.label, created_key.id
                    )));
                    success_navigate("/config/secrets/", Default::default());
                }
                Err(err) => {
                    success_message.set(None);
                    validation_error.set(Some(err.to_string()));
                }
            }
        }
    });

    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();

        let current_label = label.get_untracked();
        let current_key = public_key.get_untracked();
        let current_added_on = added_on.get_untracked();
        let current_added_by = added_by.get_untracked();
        let current_note = note.get_untracked();

        if current_label.trim().is_empty() || current_key.trim().is_empty() {
            success_message.set(None);
            validation_error.set(Some(
                "Both a key label and the backend public key are required.".into(),
            ));
            return;
        }

        validation_error.set(None);
        add_action.dispatch(crate::server::site_config::AddHmacKey {
            caller_email: caller_email.clone(),
            label: current_label,
            public_key: current_key,
            added_on: current_added_on,
            added_by: current_added_by,
            note: current_note,
        });
    };

    let status_banner = move || {
        if let Some(err_msg) = validation_error.get() {
            Some(
                view! {
                    <div style="padding: 0.75rem; border-radius: 6px; border: 1px solid var(--orb-color-danger, #dc2626); color: var(--orb-color-danger, #dc2626);">
                        <Text tag=TextTag::P>{err_msg}</Text>
                    </div>
                }
                    .into_any(),
            )
        } else if let Some(ok_msg) = success_message.get() {
            Some(
                view! {
                    <div style="padding: 0.75rem; border-radius: 6px; border: 1px solid var(--orb-color-success, #16a34a); color: var(--orb-color-success, #16a34a);">
                        <Text tag=TextTag::P>{ok_msg}</Text>
                    </div>
                }
                    .into_any(),
            )
        } else {
            None
        }
    };

    view! {
        <div class="content-flex-container">
            <Material>
                <form
                    on:submit=handle_submit
                    style="padding: 1.5rem; display: flex; flex-direction: column; gap: 1rem;"
                >
                    <div class="header-inline-button">
                        <h2 style="margin: 0 0 0.25rem 0;">"Add New HMAC Key"</h2>
                        <Divider />
                    </div>

                    <Text tag=TextTag::P block=true>
                            "Paste the public HMAC key generated on your Anima backend server to authorize signed API requests."
                    </Text>

                    {status_banner}

                    <div style="display: flex; flex-direction: column; gap: 0.35rem; width: 50%;">
                        <Field label="Label" name="label" required=true>
                            <Input
                                bind=InputBind {
                                    value: label.into(),
                                    rules: vec![InputRule::required(required)],
                                    ..Default::default()
                                }
                                appearance=InputAppearance::with_placeholder("e.g., North America West Node 1")
                            />
                        </Field>
                    </div>

                    <div style="display: flex; flex-direction: column; gap: 0.35rem;">
                        <Field label="Backend Public Key" name="public-key" required=true>
                            <Input
                                bind=InputBind {
                                    value: public_key.into(),
                                    rules: vec![InputRule::required(required)],
                                    ..Default::default()
                                }
                                appearance=InputAppearance::with_placeholder("Paste key generated by backend")
                            />
                        </Field>
                    </div>

                    <div style="display: flex; flex-direction: column; gap: 0.35rem; width: 50%;">
                        <Field label="Note" name="note">
                            <Input bind=note appearance=InputAppearance::with_placeholder("What’s this token for?") />
                        </Field>
                    </div>

                    <div style="display: flex; justify-content: flex-end; gap: 0.75rem; margin-top: 0.5rem;">
                        <Button
                            appearance=ButtonAppearance::Secondary
                            attr:r#type="button"
                            on:click=move |_| {
                                navigate("/config/secrets/", Default::default());
                            }
                        >
                            "Back"
                        </Button>

                        <Button
                            appearance=ButtonAppearance::Primary
                            attr:r#type="submit"
                            disabled=pending
                        >
                            {move || if pending.get() { "Saving..." } else { "Save HMAC Key" }}
                        </Button>
                    </div>
                </form>
            </Material>
        </div>
    }
        .into_any()
}