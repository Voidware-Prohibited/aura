use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, HmacKeyItem, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, ButtonSize, Caption2Strong, Card, CardContent, Field, Icon, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule, Material, MaterialElevation, MaterialVariant, MessageBar, MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout, MessageBarTitle, Select, Box, Skeleton, SkeletonItem, Step, StepStatus, Stepper, Tag, Text, TextTag, CardPreview, EmptyState, Combobox, ComboboxBind, ComboboxAppearance, ComboboxOption, TextWeight, Link, TextAlign, Divider, TagPicker, TagPickerBind, TagPickerControl, TagPickerGroup, TagPickerInput, TagPickerOption, Caption2, Persona, PersonaConfig};
use orbital_base_components::{BorderRadius, ComboboxSize, SkeletonItemSize, SpacingInset, StrokeWidth, ThemeColor};
use crate::app::{use_app_bar_section, use_page_title};
use crate::components::server_environment::ServerEnvironment;

#[component]
pub fn SiteConfigurationServers() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let initialized = RwSignal::new(false);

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
                {move || match config_resource.get() {
                    Some(Err(e)) => view! {
                        <div class="orbital-alert orbital-alert-error">
                            {e.to_string()}
                        </div>
                    }.into_any(),
                    Some(Ok(_)) => view! {

                            <div class="content-flex-container" style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>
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
pub fn InitialEmptyState(
) -> impl IntoView {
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
                message="No results"
                description="Try adjusting your search or filters."
                icon=icondata::AiSearchOutlined
            />
        </Box>
    }
}

#[component]
pub fn ValidationState(
) -> impl IntoView {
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
pub fn SiteConfigurationServersAddServer() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let initialized = RwSignal::new(false);

    let value = RwSignal::new(String::new());
    let required = Signal::from(true);

    let key_value = RwSignal::new(String::new());
    let selected_key = RwSignal::new(Vec::<String>::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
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
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Dismiss"</Button>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>
                                <div class="wizard-flex-container">
                                    <div class="aura-stepper-container">
                                        <Stepper vertical=false>
                                            <Step slot:steps label="Begin" status=StepStatus::Done />
                                            <Step slot:steps label="Connection" status=StepStatus::Active />
                                            <Step slot:steps label="Authentication" status=StepStatus::Pending />
                                            <Step slot:steps label="Configuration" status=StepStatus::Pending />
                                        </Stepper>
                                    </div>
                                    <Material>
                                        <div style="padding: 16px; gap: 16px">
                                            <div style="display: flex; flex-direction: row; align-items: flex-start; gap: 16px">
                                                <div style="flex-grow: 1">
                                                    <Field label="Server Address" name="address" required=true>
                                                        <Input
                                                            bind=InputBind {
                                                                value: value.into(),
                                                                rules: vec![InputRule::required(required)],
                                                                ..Default::default()
                                                            }
                                                            appearance=InputAppearance::email("Hostname or IP Address")
                                                        />
                                                    </Field>
                                                </div>
                                                <div>
                                                    <Field label="Port">
                                                        <Input bind=value appearance=InputAppearance::with_placeholder("1234") />
                                                    </Field>
                                                </div>

                                                <div style="display: inline-flex; align-items: center; gap: 6px; margin-top: 22px; height: 32px; flex-grow: 1">
                                                    <Icon icon=icondata::AiCheckCircleOutlined class="validation valid"/>
                                                    <Caption2Strong class="validation valid">Valid Address</Caption2Strong>
                                                </div>
                                            </div>

                                            <InitialEmptyState />
                                            <ValidationState />

                                            <Card class="box-server-preview">
                                                <CardPreview class="box-server-preview-hero">

                                                    <div style="display:inline-flex; flex-direction: row; padding: 16px">
                                                        <div>
                                                            <div class="box-server-preview-hero-image">
                                                                <Image config=ImageConfig::framed(
                                                                    "https://picsum.photos/380",
                                                                    "Rounded thumbnail",
                                                                    "100px",
                                                                    "100px",
                                                                ).with_shape(ImageShape::Rounded) />
                                                            </div>
                                                        </div>
                                                        <div style="display:block;">
                                                            <div style="display:inline-flex; ">
                                                                <span class="box-server-preview-hero-title">[EN] PVP/PVE Requiem Survival #01 HARDCORE Realism, Mod list long server name</span>
                                                                <span class="box-server-preview-hero-player-count">000/000</span>
                                                                <div class="box-server-preview-hero-network">Online</div>
                                                            </div>
                                                            <div style="display: flex; gap: 8px; flex-grow: 1; flex-wrap: wrap">
                                                                <div style="display: flex; gap: 8px; flex-wrap: wrap; flex-grow: 1">
                                                                    <Tag class="tag-compact">"ESRB E"</Tag>
                                                                    <Tag class="tag-compact">"PEGI E"</Tag>
                                                                </div>
                                                                <div style="display: flex; gap: 8px; flex-wrap: wrap" >
                                                                    <Tag class="tag-compact">"Public"</Tag>
                                                                    <Tag class="tag-compact">"Release"</Tag>
                                                                </div>
                                                            </div>
                                                        </div>
                                                    </div>
                                                </CardPreview>
                                                <CardContent class="box-server-preview-content">
                                                    <ServerEnvironment />
                                                </CardContent>
                                            </Card>

                                        </div>
                                    </Material>

                                    <div style="display:flex; gap 16px">
                                        <div style="display: inline-flex; flex-grow: 1">
                                            <Button appearance=ButtonAppearance::Secondary>
                                                <Icon icon=icondata::AiLeftOutlined />
                                                "Previous"
                                            </Button>
                                        </div>
                                        <div style="display: inline-flex;">
                                            <Button appearance=ButtonAppearance::Primary>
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
pub fn SiteConfigurationServersAddServerKey() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let initialized = RwSignal::new(false);

    let key_value = RwSignal::new(String::new());
    let selected_key = RwSignal::new(Vec::<String>::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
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
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Dismiss"</Button>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>
                                <div class="wizard-flex-container">
                                    <div class="aura-stepper-container">
                                        <Stepper vertical=false>
                                            <Step slot:steps label="Begin" status=StepStatus::Done />
                                            <Step slot:steps label="Connection" status=StepStatus::Done />
                                            <Step slot:steps label="Authentication" status=StepStatus::Active />
                                            <Step slot:steps label="Configuration" status=StepStatus::Pending />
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

                                            <Text block=true>"Please select the HMAC Key for "<Text weight=TextWeight::Bold>"Selected Server name"</Text>" to continue."</Text>

                                            <div style="margin: 16px 0;">
                                                <Field label="Key" required=true>
                                                    <Combobox
                                                        bind=ComboboxBind::new(key_value, selected_key)
                                                        appearance=ComboboxAppearance { clearable: true, ..Default::default() }
                                                    >
                                                        <ComboboxOption value="apple".to_string() text="Apple" />
                                                        <ComboboxOption value="banana".to_string() text="Banana" />
                                                    </Combobox>
                                                </ Field>
                                            </div>

                                            <SiteConfigurationServersAddServerKeyDefaultState />

                                            <SiteConfigurationServersAddServerKeyPendingState />

                                            <SiteConfigurationServersAddServerKeyFailureState />

                                            <SiteConfigurationServersAddServerKeySuccessState />

                                        </div>
                                    </Material>

                                    <div style="display:flex; gap 16px">
                                        <div style="display: inline-flex; flex-grow: 1">
                                            <Button appearance=ButtonAppearance::Secondary>
                                                <Icon icon=icondata::AiLeftOutlined />
                                                "Previous"
                                            </Button>
                                        </div>
                                        <div style="display: inline-flex;">
                                            <Button appearance=ButtonAppearance::Primary>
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
pub fn SiteConfigurationServersAddServerSuccess() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let initialized = RwSignal::new(false);

    let key_value = RwSignal::new(String::new());
    let selected_key = RwSignal::new(Vec::<String>::new());

    let value = RwSignal::new(String::new());
    let selected = RwSignal::new(Vec::<String>::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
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
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Dismiss"</Button>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>
                                <div class="wizard-flex-container">
                                    <div class="aura-stepper-container">
                                        <Stepper vertical=false>
                                            <Step slot:steps label="Begin" status=StepStatus::Done />
                                            <Step slot:steps label="Connection" status=StepStatus::Done />
                                            <Step slot:steps label="Authentication" status=StepStatus::Done />
                                            <Step slot:steps label="Configuration" status=StepStatus::Active />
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

                                            <Text block=true>"Configure "<Text weight=TextWeight::Bold>"Selected Server name"</Text>" to continue."</Text>

                                            <div style="margin: 16px 0; display: flex; flex-direction: row; gap: 16px; align-items: flex-end;">
                                                <div style="flex-grow: 1;">
                                                    <Field label="Cluster">
                                                        <Caption2>"Add this Server to an existing Cluster"</Caption2>
                                                        <Combobox
                                                            bind=ComboboxBind::new(key_value, selected_key)
                                                            appearance=ComboboxAppearance { clearable: true, ..Default::default() }
                                                        >
                                                            <ComboboxOption value="apple".to_string() text="Apple" />
                                                            <ComboboxOption value="banana".to_string() text="Banana" />
                                                        </Combobox>
                                                    </ Field>
                                                </div>
                                                <Button appearance=ButtonAppearance::Secondary icon=icondata::AiPlusOutlined>
                                                    "Create New Cluster"
                                                </Button>
                                            </div>

                                            <Field label="Tags">
                                            <Caption2>"Add tags to organize you servers."</Caption2>
                                                <TagPicker bind=TagPickerBind::new(selected)>
                                                    <TagPickerControl slot>
                                                        <TagPickerGroup>
                                                            {move || selected.get().into_iter().map(|value| {
                                                                let label = match value.as_str() {
                                                                    "first" => "First".to_string(),
                                                                    "second" => "Second".to_string(),
                                                                    "third" => "Third".to_string(),
                                                                    _ => value.clone(),
                                                                };
                                                                view! { <Tag value=value.clone()>{label}</Tag> }
                                                            }).collect_view()}
                                                            <TagPickerInput />
                                                        </TagPickerGroup>
                                                    </TagPickerControl>
                                                    <TagPickerOption value="first".to_string() text="First" />
                                                    <TagPickerOption value="second".to_string() text="Second" />
                                                    <TagPickerOption value="third".to_string() text="Third" />
                                                </TagPicker>
                                            </Field>

                                            <Field label="Note">
                                                <Caption2>"Add a short note that other Admins can see."</Caption2>
                                                <Input bind=value appearance=InputAppearance::with_placeholder("1234") />
                                            </Field>

                                        </div>
                                    </Material>

                                    <div style="display:flex; gap 16px">
                                        <div style="display: inline-flex; flex-grow: 1">
                                            <Button appearance=ButtonAppearance::Secondary>
                                                <Icon icon=icondata::AiLeftOutlined />
                                                "Previous"
                                            </Button>
                                        </div>
                                        <div style="display: inline-flex;">
                                            <Button appearance=ButtonAppearance::Primary>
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
    let initialized = RwSignal::new(false);

    let key_value = RwSignal::new(String::new());
    let selected_key = RwSignal::new(Vec::<String>::new());
    let required = Signal::from(true);

    let value = RwSignal::new(String::new());
    let selected = RwSignal::new(Vec::<String>::new());

    use_page_title(tr!("site-configuration-overview"));
    use_app_bar_section(tr!("nav-site-configuration"), Some("/config".to_string()));

    // Optional: Re-update on client if language changes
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
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Dismiss"</Button>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>
                                <div class="wizard-flex-container">
                                    <Material>
                                        <div style="padding: 16px; gap: 16px">

                                            <div style="margin-bottom: 16px;">
                                                <h3 class="text-lg font-semibold border-b pb-2" style="margin-bottom: 0">
                                                    {move || tr!("title-config-secrets-api-tokens")}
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
                                                                value: value.into(),
                                                                rules: vec![InputRule::required(required)],
                                                                ..Default::default()
                                                            }
                                                            appearance=InputAppearance::email("Cluster Name")
                                                        />
                                                    </Field>
                                                    <div style="width: fit-content; margin-top: 16px">
                                                        <Field label="Cluster Short Name" required=true>
                                                            <Caption2>"A short Identifier name."</Caption2>
                                                            <Input
                                                                bind=InputBind {
                                                                    value: value.into(),
                                                                    rules: vec![InputRule::required(required)],
                                                                    ..Default::default()
                                                                }
                                                                appearance=InputAppearance::email("Cluster Name")
                                                            />
                                                        </Field>
                                                    </div>
                                                </div>
                                                <div>
                                                    <div style="width: fit-content; margin-left: 16px">
                                                        <Image config=ImageConfig::framed(
                                                            "https://i.pravatar.cc/150?img=1",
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
                                                            appearance=ComboboxAppearance { clearable: true, multiselect: Signal::from(true), size:Signal::from(ComboboxSize::Large),..Default::default() }
                                                        >
                                                            <ComboboxOption value="apple".to_string() text="Apple" />
                                                            <ComboboxOption value="banana".to_string() text="Banana" />
                                                        </Combobox>
                                                    </ Field>
                                                </div>

                                            <Field label="Note">
                                                <Caption2>"Add a short note that other Admins can see."</Caption2>
                                                <Input bind=value appearance=InputAppearance::with_placeholder("1234") />
                                            </Field>

                                        </div>
                                    </Material>

                                    <div style="display:flex; gap 16px">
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