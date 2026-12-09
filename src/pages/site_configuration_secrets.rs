use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, HmacKeyItem, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, Dialog, DialogActions, DialogBody, DialogContent, DialogSurface, DialogTitle, Field, Icon, Input, InputAppearance, InputBind, InputRule, Link, Material, Select, Text, TextTag, TextWeight};
use orbital::primitives::Divider;
use crate::app::{use_app_bar_section, use_page_title};

#[component]
pub fn ApiTokenEntry() -> impl IntoView {
    view! {
        <div class="secret-entry-row">
            <div>
                <div class="secret-entry-row-left-slot">
                    <Icon icon=icondata::BsKey width="32px" height="32px" class="secret-entry-row-icon"/>
                    <span class="secret-entry-row-tag">Token</span>
                </div>
            </div>
            <div class="secret-entry-row-center-slot" style="flex-grow: 1">
                <div style="display: flex; flex-direction: column; flex-grow: 1">
                    <Link href="#" class="secret-entry-row-key-link">Key Name Span Text</Link>
                    <Text class="secret-entry-row-key-scope">admin:org, admin:public_key, admin:repo_hook, repo, user, workflow</Text>
                    <Text class="secret-entry-row-key-text">Added on Jan 22, 2026</Text>
                    <Text class="secret-entry-row-key-text">Last used within the last 11 months Read/write</Text>
                </div>
            </div>
            <div class="secret-entry-right-slot">
                <Button appearance=ButtonAppearance::Secondary class="button-compact button-red">
                    "Delete"
                </Button>
            </div>
        </div>
    }
}

#[component]
pub fn KeyEntry(
    index: usize,
    key: HmacKeyItem,
    hmac_keys: RwSignal<Vec<HmacKeyItem>>,
    caller_email: Signal<String>,
) -> impl IntoView {
    let show_confirm = RwSignal::new(false);
    let delete_error = RwSignal::new(Option::<String>::None);

    let delete_action = ServerAction::<crate::server::site_config::DeleteHmacKey>::new();
    let pending = delete_action.pending();

    let key_id_for_effect = key.id.clone();
    let key_id_for_submit = key.id.clone();
    let key_label = StoredValue::new(key.label.clone());
    // let caller_email = StoredValue::new(caller_email);
    let key_id_for_submit = StoredValue::new(key.id.clone());

    // Remove the key from local UI state after the database deletion succeeds
    Effect::new(move |_| {
        if let Some(res) = delete_action.value().get() {
            match res {
                Ok(()) => {
                    show_confirm.set(false);
                    delete_error.set(None);
                    hmac_keys.update(|keys| keys.retain(|k| k.id != key_id_for_effect));
                }
                Err(err) => {
                    delete_error.set(Some(err.to_string()));
                }
            }
        }
    });

    let confirm_modal = view! {
        <Show when=move || show_confirm.get()>

            <Dialog open=true>
                <DialogSurface>
                    <DialogBody>
                        <DialogTitle>"Delete HMAC Key?"</DialogTitle>
                        <DialogContent>
                            <Text block=true>"Are you sure you want to delete '"
                                <Text weight=TextWeight::Semibold>
                                    {key_label.get_value()}
                                </Text>
                                "' ?"
                            </Text>
                            <Text block=true>"Any backend services signing requests with this key will immediately lose access."</Text>
                        </DialogContent>
                        <DialogActions>
                            <Button
                                    appearance=ButtonAppearance::Secondary
                                    attr:r#type="button"
                                    disabled=pending
                                    on:click=move |_| {
                                        delete_error.set(None);
                                        show_confirm.set(false);
                                    }
                                >
                                    "Cancel"
                                </Button>

                                <Button
                                    appearance=ButtonAppearance::Primary
                                    class="button-red"
                                    attr:r#type="button"
                                    disabled=pending
                                    on:click=move |_| {
                                        delete_error.set(None);
                                        delete_action.dispatch(crate::server::site_config::DeleteHmacKey {
                                            caller_email: caller_email.get(),
                                            key_id: key_id_for_submit.get_value(),
                                        });
                                    }
                                >
                                    {move || if pending.get() { "Deleting..." } else { "Delete Key" }}
                                </Button>
                        </DialogActions>
                    </DialogBody>
                </DialogSurface>
            </Dialog>
        </Show>
    }
        .into_any();

    view! {
        <div class="secret-entry-row">
            <div>
                <div class="secret-entry-row-left-slot">
                    <Icon icon=icondata::BsKey width="32px" height="32px" class="secret-entry-row-icon"/>
                    <span class="secret-entry-row-tag">"HMAC"</span>
                </div>
            </div>
            <div class="secret-entry-row-center-slot" style="flex-grow: 1">
                <div style="display: flex; flex-direction: column; flex-grow: 1">
                    <div style="display: inline-flex">
                        <Text class="secret-entry-row-key-title">{key.label}</Text>
                        <Text class="secret-entry-row-key-last-used">"Last used within the last 11 months"</Text>
                    </div>
                    <Text class="secret-entry-row-key-text">"Added on "{key.added_on}</Text>
                    <Text class="secret-entry-row-key-text">"Added by "{key.added_by}</Text>
                    <Text class="secret-entry-row-key-note">"Note: "{key.note}</Text>
                </div>
            </div>
            <div class="secret-entry-right-slot">
                <Button
                    appearance=ButtonAppearance::Secondary
                    class="button-compact button-red"
                    attr:r#type="button"
                    on:click=move |_| {
                        delete_error.set(None);
                        show_confirm.set(true);
                    }
                >
                    "Delete"
                </Button>
            </div>

            {confirm_modal}
        </div>
    }
        .into_any()
}




#[component]
fn HmacKeysList(
    hmac_keys: RwSignal<Vec<HmacKeyItem>>,
    caller_email: Signal<String>,
) -> impl IntoView {
    let caller_email = StoredValue::new(caller_email);
    view! {
        <Show
            when=move || !hmac_keys.with(|keys| keys.is_empty())
            fallback=|| {
                view! {
                    <div style="padding: 1rem; border: 1px dashed currentColor; opacity: 0.7;">
                        <p>"No HMAC keys configured yet. Click 'Add Key' to create one."</p>
                    </div>
                }
                .into_any()
            }
        >
            <div class="secrets-section">
                <Text weight=TextWeight::Bold>"Active Keys"</Text>
                <div class="secrets-box">
                    <ul class="secrets-list">
                        {move || {
                            hmac_keys
                                .get()
                                .into_iter()
                                .enumerate()
                                .map(|(index, key)| {
                                    view! {
                                        <li class="secrets-list-item">
                                            <KeyEntry index=index key=key hmac_keys=hmac_keys caller_email=caller_email.get_value()/>
                                        </li>
                                    }
                                    .into_any()
                                })
                                .collect_view()
                        }}
                    </ul>
                </div>
            </div>
        </Show>
    }
        .into_any()
}

#[component]
pub fn SiteConfigurationSecrets() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = Signal::derive(move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    });

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));

    let hmac_keys = RwSignal::new(Vec::<HmacKeyItem>::new());
    let initialized = RwSignal::new(false);


    // Hydrate local form signals once initial DB config loads
    Effect::new(move |_| {
        if let Some(Ok(cfg)) = config_resource.get() {
            if !initialized.get_untracked() {
                hmac_keys.set(cfg.hmac_keys);
                initialized.set(true);
            }
        }
    });

    let value = RwSignal::new(String::new());
    let general_site_name_value = RwSignal::new(String::new());
    let theme_default_mode_value = RwSignal::new(String::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    view! {
        <div class="orbital-container max-w-3xl mx-auto p-6 space-y-8">
            <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
                {move || match config_resource.get() {
                    Some(Err(e)) => view! {
                        <div class="orbital-alert orbital-alert-error">
                            {e.to_string()}
                        </div>
                    }.into_any(),
                    Some(Ok(_)) => view! {
                            <div class="content-flex-container">
                                <Material>
                                    <div style="padding: 16px">
                                    <section class="orbital-card p-6 space-y-4">

                                        <div class="header-inline-button">
                                            <div style="display: flex; margin: 8px 0;">
                                                <div style="flex-grow: 1;">
                                                    <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                                        {move || tr!("title-config-secrets-api-tokens")}
                                                    </h3>
                                                </div>
                                                <div>
                                                    <Button appearance=ButtonAppearance::Primary>
                                                        {move || tr!("button-config-secrets-new-api-token")}
                                                    </Button>
                                                </div>
                                            </div>
                                            <Divider />
                                        </div>

                                        <Text tag=TextTag::P block=true>"This is a list of API Tokens keys associated with this site. Remove any keys that you do not recognize."</Text>

                                        <div class="secrets-section">
                                            <Text weight=TextWeight::Bold>"Active Tokens"</Text>
                                            <div class="secrets-box">
                                                <ul class="secrets-list">
                                                    <li class="secrets-list-item">
                                                        <ApiTokenEntry />
                                                    </li>
                                                    <li class="secrets-list-item">
                                                        <ApiTokenEntry />
                                                    </li>
                                                </ul>
                                            </div>
                                            <Text tag=TextTag::P block=true>Learn more about <Link href="#guide" inline=true>"API Keys"</Link></Text>
                                        </div>
                                    </section>

                                    <section class="orbital-card p-6 space-y-4">
                                        <div style="display: flex; flex-direction: column">
                                                <div class="header-inline-button">
                                                    <div style="display: flex; margin: 8px 0;">
                                                        <div style="flex-grow: 1;">
                                                            <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                                                {move || tr!("title-config-secrets-hmac-keys")}
                                                            </h3>
                                                        </div>
                                                        <div>
                                                            <a class="link-pseudobutton primary" href="/config/secrets/keys/new/">
                                                                {move || tr!("button-config-secrets-new-hmac-key")}
                                                            </a>
                                                        </div>
                                                    </div>
                                                    <Divider />
                                                </div>
                                            </div>

                                            <Text tag=TextTag::P block=true>"This is a list of HMAC keys associated with this site. Remove any keys that you do not recognize."</Text>

                                            <div class="space-y-3">
                                                <HmacKeysList hmac_keys=hmac_keys caller_email=caller_email/>
                                            </div>

                                            <Text tag=TextTag::P block=true>Learn how to <Link href="#guide" inline=true>"generate a HMAC key from the Backend and add it to the Frontend"</Link></Text>

                                    </section>

                                    </div>
                                </Material>
                            </div>
                    }.into_any(),
                    None => view! { <div /> }.into_any(),
                }}
            </Suspense>
        </div>
    }
}
