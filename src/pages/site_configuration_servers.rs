use crate::app::{use_app_bar_section, use_page_title};
use crate::components::add_server_wizard_state::{
    AddServerWizardState, AuthPhase, ProbePhase,
};
use crate::components::server_environment::ServerEnvironment;
use crate::components::system_alert_bar::SystemAlertBar;
use crate::models::server_wizard::CreateGameServerInput;
use crate::server::game_servers::{get_add_server_options, CreateGameServer, GetAddServerOptions, ProbeGameServer, VerifyServerHmac};
use crate::server::site_config::get_site_config;
use leptos::prelude::*;
use leptos_fluent::tr;
use leptos_router::hooks::use_navigate;
use orbital::components::{
    Box, Button, ButtonAppearance, ButtonSize, Caption2, Caption2Strong, Card, CardContent,
    CardPreview, Combobox, ComboboxAppearance, ComboboxBind, ComboboxOption, Divider, EmptyState,
    Field, Icon, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule,
    Link, Material, Skeleton, SkeletonItem, Step, StepStatus, Stepper, Tag, TagPicker,
    TagPickerBind, TagPickerControl, TagPickerGroup, TagPickerInput, TagPickerOption, Text,
    TextAlign, TextWeight,
};
use orbital::{AuthContext, AuthSession};
use orbital_base_components::{
    BorderRadius, ComboboxSize, SkeletonItemSize, SpacingInset, StrokeWidth, ThemeColor,
};

#[component]
pub fn SiteConfigurationServers() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match config_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                Some(Ok(_)) => view! {
                    <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                        <SystemAlertBar />
                        <Material>
                            <div style="padding: 16px">
                                <div style="margin-bottom: 16px;">
                                    <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                        {move || tr!("title-config-secrets-api-tokens")}
                                    </h3>
                                    <Divider />
                                </div>

                                <Text>"Servers can be organized into Clusters"</Text>

                                <div style="display: inline-flex; gap: 16px; padding: 16px">
                                    <a class="link-pseudobutton secondary" href="/config/servers/add/">
                                        <Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>
                                        "Add New Server"
                                    </a>
                                    <a class="link-pseudobutton secondary" href="/config/servers/import/">
                                        <Icon icon=icondata::BiImportRegular class="link-pseudobutton-icon"/>
                                        "Import Servers"
                                    </a>
                                </div>

                                <div style="margin-bottom: 16px;">
                                    <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                        {move || tr!("title-config-secrets-api-tokens")}
                                    </h3>
                                    <Divider />
                                </div>

                                <Text>"Servers can be organized into Clusters"</Text>

                                <div style="display: inline-flex; gap: 16px; padding: 16px">
                                    <a class="link-pseudobutton secondary" href="/config/servers/newcluster/">
                                        <Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>
                                        "Create New Cluster"
                                    </a>
                                </div>
                            </div>
                        </Material>
                    </div>
                }.into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}

#[component]
pub fn InitialEmptyState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
            class="box-server-preview"
        >
            <EmptyState
                message="No server connected"
                description="Enter a server address and port above to check its /aps/v1/health endpoint."
                icon=icondata::AiSearchOutlined
            />
        </Box>
    }
}

#[component]
pub fn ValidationState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
            class="box-server-preview"
        >
            <Skeleton>
                <SkeletonItem size=Signal::from(SkeletonItemSize::S120) />
                <div style="width: 70%; margin-top: 12px;">
                    <SkeletonItem size=Signal::from(SkeletonItemSize::S16) />
                </div>
            </Skeleton>
        </Box>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerBegin() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match config_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                Some(Ok(_)) => view! {
                    <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                        <SystemAlertBar />
                        <div class="wizard-flex-container">
                            <div class="aura-stepper-container">
                                <Stepper vertical=false>
                                    <Step slot:steps label="Begin" status=StepStatus::Active />
                                    <Step slot:steps label="Connect" status=StepStatus::Pending />
                                    <Step slot:steps label="Authenticate" status=StepStatus::Pending />
                                    <Step slot:steps label="Topology" status=StepStatus::Pending />
                                </Stepper>
                            </div>
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <h3 class="text-lg font-semibold">"Server Regions"</h3>
                                    <Divider/>

                                    <Text block=true>"A One or Two Line Description of this section and its elements"</Text>

                                    <Text block=true>"A One or Two Line Description of this section and its elements"</Text>

                                    <Text block=true>"A One or Two Line Description of this section and its elements"</Text>
                                </div>
                            </Material>

                            <div style="display:flex; gap: 16px">
                                <div style="display: inline-flex; flex-grow: 1">
                                    <a href="/config/servers/" class="link-pseudobutton secondary">
                                        <Icon icon=icondata::AiLeftOutlined />
                                        "Cancel"
                                    </a>
                                </div>
                                <div style="display: inline-flex;">
                                    <a href="/config/servers/add/connect" class="link-pseudobutton primary">
                                        "Next"
                                        <Icon icon=icondata::AiRightOutlined />
                                    </a>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerConnect() -> impl IntoView {
    let wizard = expect_context::<AddServerWizardState>();
    let navigate = StoredValue::new(use_navigate());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    let probe_action = ServerAction::<ProbeGameServer>::new();
    let probe_value = probe_action.value();
    let probe_request_seq = RwSignal::new(0_u64);

    // Trigger health check automatically as the user types address or port (debounced)
    Effect::new(move |_| {
        let addr = wizard.address.get().trim().to_string();
        let port_str = wizard.port.get().trim().to_string();

        if addr.is_empty() {
            probe_request_seq.update(|seq| *seq = seq.wrapping_add(1));
            wizard.probe_phase.set(ProbePhase::Initial);
            wizard.probed_server.set(None);
            wizard.probe_error.set(None);
            return;
        }

        let port = match port_str.parse::<u16>() {
            Ok(p) if p > 0 => p,
            _ => {
                probe_request_seq.update(|seq| *seq = seq.wrapping_add(1));
                wizard.probe_phase.set(ProbePhase::Invalid);
                wizard.probed_server.set(None);
                wizard.probe_error.set(Some("Enter a valid port (1-65535).".to_string()));
                return;
            }
        };

        // Reset downstream auth state if target address/port changes
        wizard.auth_phase.set(AuthPhase::Default);
        wizard.probe_phase.set(ProbePhase::Validating);
        wizard.probe_error.set(None);

        let next_seq = probe_request_seq.get_untracked().wrapping_add(1);
        probe_request_seq.set(next_seq);

        set_timeout(
            move || {
                if probe_request_seq.get_untracked() == next_seq {
                    probe_action.dispatch(ProbeGameServer { address: addr, port });
                }
            },
            std::time::Duration::from_millis(450),
        );
    });

    // Sync ServerAction result into shared wizard state
    Effect::new(move |_| {
        if let Some(res) = probe_value.get() {
            match res {
                Ok(info) => {
                    wizard.probed_server.set(Some(info));
                    wizard.probe_phase.set(ProbePhase::Valid);
                    wizard.probe_error.set(None);
                }
                Err(err) => {
                    wizard.probed_server.set(None);
                    wizard.probe_phase.set(ProbePhase::Invalid);
                    wizard.probe_error.set(Some(err.to_string()));
                }
            }
        }
    });

    let can_advance = Signal::derive(move || wizard.probe_phase.get() == ProbePhase::Valid);

    view! {
        <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
            <SystemAlertBar />
            <div class="wizard-flex-container">
                <div class="aura-stepper-container">
                    <Stepper vertical=false>
                        <Step slot:steps label="Begin" status=StepStatus::Done />
                        <Step slot:steps label="Connect" status=StepStatus::Active />
                        <Step slot:steps label="Authenticate" status=StepStatus::Pending />
                        <Step slot:steps label="Topology" status=StepStatus::Pending />
                    </Stepper>
                </div>

                <Material>
                    <div style="padding: 16px; display: flex; flex-direction: column; gap: 16px">
                        <div style="display: flex; flex-direction: row; align-items: flex-start; gap: 16px">
                            <div style="flex-grow: 1">
                                <Field label="Server Address" name="address" required=true>
                                    <Input
                                        bind=InputBind {
                                            value: wizard.address.into(),
                                            rules: vec![InputRule::required(Signal::from(true))],
                                            ..Default::default()
                                        }
                                        appearance=InputAppearance::with_placeholder("Hostname or IP Address")
                                    />
                                </Field>
                            </div>
                            <div>
                                <Field label="Port" required=true>
                                    <Input
                                        bind=wizard.port
                                        appearance=InputAppearance::with_placeholder("27015")
                                    />
                                </Field>
                            </div>

                            <div style="display: inline-flex; align-items: center; gap: 6px; margin-top: 22px; height: 32px; flex-grow: 1">
                                {move || match wizard.probe_phase.get() {
                                    ProbePhase::Valid => view! {
                                        <Icon icon=icondata::AiCheckCircleOutlined class="validation valid"/>
                                        <Caption2Strong class="validation valid">"Valid Address"</Caption2Strong>
                                    }.into_any(),
                                    ProbePhase::Invalid => view! {
                                        <Icon icon=icondata::AiCloseCircleOutlined class="validation red"/>
                                        <Caption2Strong class="validation red">
                                            {move || wizard.probe_error.get().unwrap_or_else(|| "Connection Failed".to_string())}
                                        </Caption2Strong>
                                    }.into_any(),
                                    _ => view! { <span /> }.into_any(),
                                }}
                            </div>
                        </div>

                        {move || match wizard.probe_phase.get() {
                            ProbePhase::Initial | ProbePhase::Invalid => view! { <InitialEmptyState /> }.into_any(),
                            ProbePhase::Validating => view! { <ValidationState /> }.into_any(),
                            ProbePhase::Valid => {
                                let info = wizard.probed_server.get().unwrap_or_default();
                                let players = format!("{:03}/{:03}", info.player_count, info.max_players);
                                view! {
                                    <Card class="box-server-preview">
                                        <CardPreview class="box-server-preview-hero">
                                            <div style="display:inline-flex; flex-direction: row; padding: 16px; gap: 16px">
                                                <div>
                                                    <div class="box-server-preview-hero-image">
                                                        <Image config=ImageConfig::framed(
                                                            info.hero_image_url,
                                                            "Rounded thumbnail",
                                                            "100px",
                                                            "100px",
                                                        ).with_shape(ImageShape::Rounded) />
                                                    </div>
                                                </div>
                                                <div style="display:block;">
                                                    <div style="display:inline-flex; gap: 8px; align-items: center;">
                                                        <span class="box-server-preview-hero-title">{info.display_name}</span>
                                                        <span class="box-server-preview-hero-player-count">{players}</span>
                                                        <div class="box-server-preview-hero-network">{info.status}</div>
                                                    </div>
                                                    <div style="display: flex; gap: 8px; flex-grow: 1; flex-wrap: wrap; margin-top: 8px">
                                                        <div style="display: flex; gap: 8px; flex-wrap: wrap; flex-grow: 1">
                                                            {info.ratings.into_iter().map(|r| view! { <Tag class="tag-compact">{r}</Tag> }).collect_view()}
                                                        </div>
                                                        <div style="display: flex; gap: 8px; flex-wrap: wrap">
                                                            {info.environment.into_iter().map(|e| view! { <Tag class="tag-compact">{e}</Tag> }).collect_view()}
                                                        </div>
                                                    </div>
                                                </div>
                                            </div>
                                        </CardPreview>
                                        <CardContent class="box-server-preview-content">
                                            <ServerEnvironment />
                                        </CardContent>
                                    </Card>
                                }.into_any()
                            }
                        }}
                    </div>
                </Material>

                <div style="display:flex; gap: 16px">
                    <div style="display: inline-flex; flex-grow: 1">
                        <a href="/config/servers/add/" class="link-pseudobutton secondary">
                            <Icon icon=icondata::AiLeftOutlined />
                            "Previous"
                        </a>
                    </div>
                    <div style="display: inline-flex;">
                        <Button
                            appearance=ButtonAppearance::Primary
                            disabled=Signal::derive(move || !can_advance.get())
                            on_click=Callback::new(move |_| {
                                navigate.get_value()("/config/servers/add/auth", Default::default());
                            })
                        >
                            "Next"
                            <Icon icon=icondata::AiRightOutlined />
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerKeyDefaultState() -> impl IntoView {
    view! {
        <Card class="box-server-preview">
            <CardContent class="centered-box-container">
                <div style="display: flex; justify-content: center; align-items: center; flex: 1;">
                    <div style="display: block; text-align: center">
                        <Text block=true align=TextAlign::Center>"Select a valid HMAC key to continue."</Text>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerKeyPendingState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            background=ThemeColor::NeutralBackground1
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
        >
            <div style="display: flex; justify-content: center; align-items: center; flex: 1; min-height: 400px">
                <div style="display: block; text-align: center">
                    <Icon icon=icondata::AiLockFilled class="validation pending icon-xxl"/>
                    <Text weight=TextWeight::Bold block=true align=TextAlign::Center>"Authenticating..."</Text>
                    <Skeleton>
                        <SkeletonItem size=Signal::from(SkeletonItemSize::S16) />
                    </Skeleton>
                </div>
            </div>
        </Box>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerKeyFailureState() -> impl IntoView {
    view! {
        <Box
            padding=SpacingInset::all_m()
            background=ThemeColor::NeutralBackground1
            foreground=ThemeColor::NeutralForeground1
            border_color=ThemeColor::NeutralStroke1
            radius=BorderRadius::Medium
            border_style="dashed"
            border_width=StrokeWidth::Thin
        >
            <div style="display: flex; justify-content: center; align-items: center; flex: 1; min-height: 400px">
                <div style="display: block; text-align: center">
                    <Icon icon=icondata::AiCloseCircleFilled class="validation red icon-xxl"/>
                    <Text weight=TextWeight::Bold block=true align=TextAlign::Center>"Authentication Failed."</Text>
                    <Text block=true align=TextAlign::Center>"Please try another key or learn more about "<Link>"Generating a New HMAC Key"</Link>"."</Text>
                </div>
            </div>
        </Box>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerKeySuccessState() -> impl IntoView {
    view! {
        <Card class="box-server-preview">
            <CardContent class="centered-box-container">
                <div style="display: flex; justify-content: center; align-items: center; flex: 1;">
                    <div style="display: block; text-align: center">
                        <Icon icon=icondata::AiCheckCircleFilled class="validation green icon-xxl"/>
                        <Text weight=TextWeight::Bold block=true align=TextAlign::Center>"Authentication Successful!"</Text>
                        <Text block=true align=TextAlign::Center>"Please click "<Text weight=TextWeight::Bold>"Next"</Text>" to continue."</Text>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerAuthenticate() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();
    let wizard = expect_context::<AddServerWizardState>();
    let navigate = StoredValue::new(use_navigate());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    // Guard route: redirect back to Connect if no server has been probed yet
    Effect::new(move |_| {
        if wizard.probed_server.get().is_none() {
            navigate.get_value()("/config/servers/add/connect", Default::default());
        }
    });

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };
    let options_resource = Resource::new(caller_email, |email| get_add_server_options(email));

    let verify_action = ServerAction::<VerifyServerHmac>::new();
    let verify_value = verify_action.value();

    // Auto-verify HMAC handshake when an HMAC key is chosen from the dropdown
    Effect::new(move |_| {
        let selected = wizard.selected_hmac_key_ids.get();
        let Some(key_id) = selected.first().cloned() else {
            wizard.auth_phase.set(AuthPhase::Default);
            return;
        };
        let addr = wizard.address.get_untracked();
        let port = wizard.port.get_untracked().parse::<u16>().unwrap_or(27015);
        verify_action.dispatch(VerifyServerHmac {
            address: addr,
            port,
            hmac_key_id: key_id,
        });
    });

    Effect::new(move |_| {
        if verify_action.pending().get() {
            wizard.auth_phase.set(AuthPhase::Pending);
            return;
        }
        if let Some(res) = verify_value.get() {
            match res {
                Ok(true) => wizard.auth_phase.set(AuthPhase::Success),
                Ok(false) | Err(_) => wizard.auth_phase.set(AuthPhase::Failure),
            }
        }
    });

    let server_name = move || {
        wizard
            .probed_server
            .get()
            .map(|s| s.display_name)
            .unwrap_or_else(|| "Selected Server name".to_string())
    };

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match options_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                Some(Ok(opts)) => view! {
                    <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                        <SystemAlertBar />
                        <div class="wizard-flex-container">
                            <div class="aura-stepper-container">
                                <Stepper vertical=false>
                                    <Step slot:steps label="Begin" status=StepStatus::Done />
                                    <Step slot:steps label="Connect" status=StepStatus::Done />
                                    <Step slot:steps label="Authenticate" status=StepStatus::Active />
                                    <Step slot:steps label="Topology" status=StepStatus::Pending />
                                </Stepper>
                            </div>
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-config-secrets-api-tokens")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    <Text block=true>
                                        "Please select the HMAC Key for "
                                        <Text weight=TextWeight::Bold>{server_name}</Text>
                                        " to continue."
                                    </Text>

                                    <div style="margin: 16px 0;">
                                        <Field label="Key" required=true>
                                            <Combobox
                                                bind=ComboboxBind::new(wizard.hmac_key_input, wizard.selected_hmac_key_ids)
                                                appearance=ComboboxAppearance { clearable: true, ..Default::default() }
                                            >
                                                {opts.hmac_keys.into_iter().map(|k| {
                                                    view! { <ComboboxOption value=k.id text=k.label /> }
                                                }).collect_view()}
                                            </Combobox>
                                        </Field>
                                    </div>

                                    {move || match wizard.auth_phase.get() {
                                        AuthPhase::Default => view! { <SiteConfigurationServersAddServerKeyDefaultState /> }.into_any(),
                                        AuthPhase::Pending => view! { <SiteConfigurationServersAddServerKeyPendingState /> }.into_any(),
                                        AuthPhase::Failure => view! { <SiteConfigurationServersAddServerKeyFailureState /> }.into_any(),
                                        AuthPhase::Success => view! { <SiteConfigurationServersAddServerKeySuccessState /> }.into_any(),
                                    }}
                                </div>
                            </Material>

                            <div style="display:flex; gap: 16px">
                                <div style="display: inline-flex; flex-grow: 1">
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        on_click=Callback::new(move |_| {
                                            navigate.get_value()("/config/servers/add/connect", Default::default());
                                        })
                                    >
                                        <Icon icon=icondata::AiLeftOutlined />
                                        "Previous"
                                    </Button>
                                </div>
                                <div style="display: inline-flex;">
                                    <Button
                                        appearance=ButtonAppearance::Primary
                                        disabled=Signal::derive(move || wizard.auth_phase.get() != AuthPhase::Success)
                                        on_click=Callback::new(move |_| {
                                            navigate.get_value()("/config/servers/add/topology", Default::default());
                                        })
                                    >
                                        "Next"
                                        <Icon icon=icondata::AiRightOutlined />
                                    </Button>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}

#[component]
pub fn SiteConfigurationServersAddServerTopology() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();
    let wizard = expect_context::<AddServerWizardState>();
    let navigate = StoredValue::new(use_navigate());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    // Guard route: redirect back to Authenticate if HMAC verification hasn't succeeded
    Effect::new(move |_| {
        if wizard.auth_phase.get() != AuthPhase::Success {
            navigate.get_value()("/config/servers/add/auth", Default::default());
        }
    });

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };
    let options_resource = Resource::new(caller_email, |email| get_add_server_options(email));

    let create_action = ServerAction::<CreateGameServer>::new();
    let create_value = create_action.value();

    Effect::new(move |_| {
        if let Some(Ok(_new_server_id)) = create_value.get() {
            wizard.reset();
            navigate.get_value()("/config/servers", Default::default());
        }
    });

    let on_finish = move |_| {
        let Some(probed) = wizard.probed_server.get_untracked() else {
            return;
        };
        let Some(hmac_key_id) = wizard.selected_hmac_key_ids.get_untracked().first().cloned() else {
            return;
        };
        let cluster_id = wizard
            .selected_cluster_ids
            .get_untracked()
            .first()
            .and_then(|id| id.parse::<i32>().ok());

        create_action.dispatch(CreateGameServer {
            input: CreateGameServerInput {
                address: wizard.address.get_untracked(),
                port: wizard.port.get_untracked().parse::<u16>().unwrap_or(27015),
                display_name: probed.display_name,
                hmac_key_id,
                cluster_id,
                tags: wizard.selected_tags.get_untracked(),
                note: Some(wizard.note.get_untracked()),
            },
        });
    };

    let server_name = move || {
        wizard
            .probed_server
            .get()
            .map(|s| s.display_name)
            .unwrap_or_else(|| "Selected Server name".to_string())
    };

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match options_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                Some(Ok(opts)) => view! {
                    <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                        <SystemAlertBar />
                        <div class="wizard-flex-container">
                            <div class="aura-stepper-container">
                                <Stepper vertical=false>
                                    <Step slot:steps label="Begin" status=StepStatus::Done />
                                    <Step slot:steps label="Connect" status=StepStatus::Done />
                                    <Step slot:steps label="Authenticate" status=StepStatus::Done />
                                    <Step slot:steps label="Topology" status=StepStatus::Active />
                                </Stepper>
                            </div>
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-config-secrets-api-tokens")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    <Text block=true>
                                        "Configure "
                                        <Text weight=TextWeight::Bold>{server_name}</Text>
                                        " to continue."
                                    </Text>

                                    <div style="margin: 16px 0; display: flex; flex-direction: row; gap: 16px; align-items: flex-end;">
                                        <div style="flex-grow: 1;">
                                            <Field label="Cluster">
                                                <Caption2>"Add this Server to an existing Cluster"</Caption2>
                                                <Combobox
                                                    bind=ComboboxBind::new(wizard.cluster_input, wizard.selected_cluster_ids)
                                                    appearance=ComboboxAppearance { clearable: true, ..Default::default() }
                                                >
                                                    {opts.clusters.into_iter().map(|c| {
                                                        view! {
                                                            <ComboboxOption
                                                                value=c.id.to_string()
                                                                text=format!("{} ({})", c.name, c.short_name)
                                                            />
                                                        }
                                                    }).collect_view()}
                                                </Combobox>
                                            </Field>
                                        </div>
                                        <Button
                                            appearance=ButtonAppearance::Secondary
                                            icon=icondata::AiPlusOutlined
                                            on_click=Callback::new(move |_| {
                                                navigate.get_value()("/config/servers/newcluster/", Default::default());
                                            })
                                        >
                                            "Create New Cluster"
                                        </Button>
                                    </div>

                                    <Field label="Tags">
                                        <Caption2>"Add tags to organize you servers."</Caption2>
                                        <TagPicker bind=TagPickerBind::new(wizard.selected_tags)>
                                            <TagPickerControl slot>
                                                <TagPickerGroup>
                                                    {move || wizard.selected_tags.get().into_iter().map(|tag| {
                                                        view! { <Tag value=tag.clone()>{tag}</Tag> }
                                                    }).collect_view()}
                                                    <TagPickerInput />
                                                </TagPickerGroup>
                                            </TagPickerControl>
                                            {opts.existing_tags.into_iter().map(|tag| {
                                                view! { <TagPickerOption value=tag.clone() text=tag /> }
                                            }).collect_view()}
                                        </TagPicker>
                                    </Field>

                                    <Field label="Note">
                                        <Caption2>"Add a short note that other Admins can see."</Caption2>
                                        <Input bind=wizard.note appearance=InputAppearance::with_placeholder("Optional server note") />
                                    </Field>
                                </div>
                            </Material>

                            <div style="display:flex; gap: 16px">
                                <div style="display: inline-flex; flex-grow: 1">
                                    <Button
                                        appearance=ButtonAppearance::Secondary
                                        on_click=Callback::new(move |_| {
                                            navigate.get_value()("/config/servers/add/auth", Default::default());
                                        })
                                    >
                                        <Icon icon=icondata::AiLeftOutlined />
                                        "Previous"
                                    </Button>
                                </div>
                                <div style="display: inline-flex;">
                                    <Button
                                        appearance=ButtonAppearance::Primary
                                        disabled=Signal::derive(move || create_action.pending().get())
                                        on_click=Callback::new(on_finish)
                                    >
                                        "Finish"
                                        <Icon icon=icondata::AiRightOutlined />
                                    </Button>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}

#[component]
pub fn SiteConfigurationServersNewCluster() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));

    let cluster_name = RwSignal::new(String::new());
    let cluster_short_name = RwSignal::new(String::new());
    let cluster_note = RwSignal::new(String::new());
    let key_value = RwSignal::new(String::new());
    let selected_key = RwSignal::new(Vec::<String>::new());
    let required = Signal::from(true);

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    Effect::new(move |_| {
        use_page_title(tr!("site-configuration-overview"));
        use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));
    });

    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
            {move || match config_resource.get() {
                Some(Err(e)) => view! {
                    <div class="orbital-alert orbital-alert-error">
                        {e.to_string()}
                    </div>
                }.into_any(),
                Some(Ok(_)) => view! {
                    <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                        <SystemAlertBar />
                        <div class="wizard-flex-container">
                            <Material>
                                <div style="padding: 16px; gap: 16px">
                                    <div style="margin-bottom: 16px;">
                                        <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                            {move || tr!("title-add-cluster")}
                                        </h3>
                                        <Divider />
                                    </div>

                                    <Text block=true>"Configure "<Text weight=TextWeight::Bold>"Selected Server name"</Text>" to continue."</Text>

                                    <div style="display: inline-flex; gap: 16px; width: 100%;">
                                        <div style="display: inline; flex-grow: 1;">
                                            <Field label="Cluster Name" required=true>
                                                <Caption2>"Add a short note that other Admins can see."</Caption2>
                                                <Input
                                                    bind=InputBind {
                                                        value: cluster_name.into(),
                                                        rules: vec![InputRule::required(required)],
                                                        ..Default::default()
                                                    }
                                                    appearance=InputAppearance::with_placeholder("Cluster Name")
                                                />
                                            </Field>
                                            <div style="width: fit-content; margin-top: 16px">
                                                <Field label="Cluster Short Name" required=true>
                                                    <Caption2>"A short Identifier name."</Caption2>
                                                    <Input
                                                        bind=InputBind {
                                                            value: cluster_short_name.into(),
                                                            rules: vec![InputRule::required(required)],
                                                            ..Default::default()
                                                        }
                                                        appearance=InputAppearance::with_placeholder("Short Name")
                                                    />
                                                </Field>
                                            </div>
                                        </div>
                                        <div>
                                            <div style="width: fit-content; margin-left: 16px">
                                                <Image config=ImageConfig::framed(
                                                    "https://picsum.photos/id/56/200/200",
                                                    "Rounded thumbnail",
                                                    "200px",
                                                    "200px",
                                                ).with_shape(ImageShape::Circular) />
                                                <div class="left-0 bottom-0" style="margin-left: 8px;margin-bottom: 12px">
                                                    <Button size=ButtonSize::Small>"Edit"</Button>
                                                </div>
                                            </div>
                                        </div>
                                    </div>

                                    <div style="flex-grow: 1;">
                                        <Field label="Servers">
                                            <Caption2>"Add Servers to this Cluster"</Caption2>
                                            <Combobox
                                                bind=ComboboxBind::new(key_value, selected_key)
                                                appearance=ComboboxAppearance {
                                                    clearable: true,
                                                    multiselect: Signal::from(true),
                                                    size: Signal::from(ComboboxSize::Large),
                                                    ..Default::default()
                                                }
                                            >
                                                <ComboboxOption value="apple".to_string() text="Apple" />
                                                <ComboboxOption value="banana".to_string() text="Banana" />
                                            </Combobox>
                                        </Field>
                                    </div>

                                    <div style="flex-grow: 1;">
                                        <Field label="Physical Location">
                                            <Caption2>"Closest City to this servers location"</Caption2>
                                            <Combobox
                                                bind=ComboboxBind::new(key_value, selected_key)
                                                appearance=ComboboxAppearance {
                                                    clearable: true,
                                                    size: Signal::from(ComboboxSize::Large),
                                                    ..Default::default()
                                                }
                                            >
                                                <ComboboxOption value="apple".to_string() text="Apple" />
                                                <ComboboxOption value="banana".to_string() text="Banana" />
                                            </Combobox>
                                        </Field>
                                    </div>

                                    <Field label="Note">
                                        <Caption2>"Add a short note that other Admins can see."</Caption2>
                                        <Input bind=cluster_note appearance=InputAppearance::with_placeholder("Optional cluster note") />
                                    </Field>
                                </div>
                            </Material>

                            <div style="display:flex; gap: 16px">
                                <div style="display: inline-flex; flex-grow: 1">
                                    <Button appearance=ButtonAppearance::Secondary>
                                        "Cancel"
                                    </Button>
                                </div>
                                <div style="display: inline-flex;">
                                    <Button appearance=ButtonAppearance::Primary>
                                        "Save"
                                        <Icon icon=icondata::AiRightOutlined />
                                    </Button>
                                </div>
                            </div>
                        </div>
                    </div>
                }.into_any(),
                None => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}
