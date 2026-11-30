use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, save_site_config, HmacKeyItem, SaveSiteConfig, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, Field, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule, Select};

#[component]
pub fn SiteConfigPage() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let save_action = ServerAction::<SaveSiteConfig>::new();

    let site_name = RwSignal::new(String::new());
    let hmac_keys = RwSignal::new(Vec::<HmacKeyItem>::new());
    let initialized = RwSignal::new(false);


    // Hydrate local form signals once initial DB config loads
    Effect::new(move |_| {
        if let Some(Ok(cfg)) = config_resource.get() {
            if !initialized.get_untracked() {
                site_name.set(cfg.site_name);
                hmac_keys.set(cfg.hmac_keys);
                initialized.set(true);
            }
        }
    });

    let add_key = move |_| {
        hmac_keys.update(|list| {
            list.push(HmacKeyItem {
                id: uuid::Uuid::new_v4().to_string(),
                label: String::new(),
                public_key: String::new(),
            });
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        save_action.dispatch(SaveSiteConfig {
            caller_email: caller_email(),
            payload: SiteConfigDto {
                site_name: site_name.get(),
                hmac_keys: hmac_keys.get(),
            },
        });
    };

    let value = RwSignal::new(String::new());
    let general_site_name_value = RwSignal::new(String::new());
    let theme_default_mode_value = RwSignal::new(String::new());

    view! {
        <div class="orbital-container max-w-3xl mx-auto p-6 space-y-8">
            <h2 class="orbital-heading text-2xl font-bold" style="margin-top: 0;">{move || tr!("config-general-heading")}</h2>

            <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
                {move || match config_resource.get() {
                    Some(Err(e)) => view! {
                        <div class="orbital-alert orbital-alert-error">
                            {e.to_string()}
                        </div>
                    }.into_any(),
                    Some(Ok(_)) => view! {
                        <form on:submit=on_submit class="space-y-8">
                            // GENERAL SECTION
                            <section class="orbital-card p-6 space-y-4">
                                <h3 class="text-lg font-semibold border-b pb-2">
                                    {move || tr!("config-general-heading")}
                                </h3>
                                <div class="flex flex-col gap-1">
                                    <Field label=Signal::derive(move || tr!("config-general-heading"))>
                                        <Input bind=value appearance=InputAppearance::with_placeholder("Aspira")
                                        prop:value=move || site_name.get()
                                        on:input=move |ev| site_name.set(event_target_value(&ev)) />
                                    </Field>
                                </div>
                                <div style="float: right">
                                    <Button appearance=ButtonAppearance::Primary>
                                        "Save"
                                    </Button>
                                </div>
                            </section>

                            // THEME SECTION
                            <section class="orbital-card p-6 space-y-4">
                                <h3 class="text-lg font-semibold border-b pb-2">
                                    {move || tr!("config-theme-heading")}
                                </h3>
                                <div data-testid="image-rounded">
                                    <Image config=ImageConfig::framed(
                                        "https://picsum.photos/80",
                                        "Rounded thumbnail",
                                        "80px",
                                        "80px",
                                    ).with_shape(ImageShape::Rounded) />
                                </div>
                                <Button appearance=ButtonAppearance::Primary>
                                    "Save"
                                </Button>
                                <Field label="Default Mode">
                                        <Select bind=theme_default_mode_value>
                                            <option value="light">"Light Mode"</option>
                                            <option value="dark">"Dark Mode"</option>
                                        </Select>
                                </Field>
                            </section>

                            // SECRETS SECTION
                            <section class="orbital-card p-6 space-y-4">
                                <div class="flex items-center justify-between border-b pb-2">
                                    <h3 class="text-lg font-semibold">
                                        {move || tr!("config-secrets-heading")}
                                    </h3>
                                    <button
                                        type="button"
                                        class="orbital-btn orbital-btn-secondary text-sm"
                                        on:click=add_key
                                    >
                                        {move || tr!("config-add-key-btn")}
                                    </button>
                                </div>

                                <div class="space-y-3">
                                    <For
                                        each=move || hmac_keys.get().into_iter().enumerate()
                                        key=|(_, item)| item.id.clone()
                                        children=move |(idx, item)| {
                                            view! {
                                                <div class="flex flex-col sm:flex-row gap-2 items-start sm:items-center">
                                                    <input
                                                        type="text"
                                                        class="orbital-input sm:w-1/3"
                                                        placeholder=move || tr!("config-hmac-label-placeholder")
                                                        prop:value=item.label
                                                        on:input=move |ev| {
                                                            let val = event_target_value(&ev);
                                                            hmac_keys.update(|list| {
                                                                if let Some(entry) = list.get_mut(idx) {
                                                                    entry.label = val;
                                                                }
                                                            });
                                                        }
                                                    />
                                                    <input
                                                        type="text"
                                                        class="orbital-input font-mono flex-1"
                                                        placeholder=move || tr!("config-hmac-key-placeholder")
                                                        prop:value=item.public_key
                                                        on:input=move |ev| {
                                                            let val = event_target_value(&ev);
                                                            hmac_keys.update(|list| {
                                                                if let Some(entry) = list.get_mut(idx) {
                                                                    entry.public_key = val;
                                                                }
                                                            });
                                                        }
                                                    />
                                                    <button
                                                        type="button"
                                                        class="orbital-btn orbital-btn-danger text-sm"
                                                        on:click=move |_| {
                                                            hmac_keys.update(|list| {
                                                                if idx < list.len() {
                                                                    list.remove(idx);
                                                                }
                                                            });
                                                        }
                                                    >
                                                        {move || tr!("config-remove-key-btn")}
                                                    </button>
                                                </div>
                                            }
                                        }
                                    />
                                </div>
                            </section>

                            <div class="flex items-center gap-4">
                                <button
                                    type="submit"
                                    class="orbital-btn orbital-btn-primary"
                                    disabled=move || save_action.pending().get()
                                >
                                    {move || if save_action.pending().get() {
                                        tr!("config-saving-btn")
                                    } else {
                                        tr!("config-save-btn")
                                    }}
                                </button>

                                {move || save_action.value().get().map(|res| match res {
                                    Ok(()) => view! {
                                        <span class="text-green-600 text-sm">
                                            {move || tr!("config-saved-msg")}
                                        </span>
                                    }.into_any(),
                                    Err(e) => view! {
                                        <span class="text-red-600 text-sm">{e.to_string()}</span>
                                    }.into_any(),
                                })}
                            </div>
                        </form>
                    }.into_any(),
                    None => view! { <div /> }.into_any(),
                }}
            </Suspense>
        </div>
    }
}
