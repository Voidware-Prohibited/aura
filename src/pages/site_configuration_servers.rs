use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, save_site_config, HmacKeyItem, SaveSiteConfig, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, ButtonSize, Caption2Strong, Card, CardContent, Field, Icon, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule, Material, MaterialElevation, MaterialVariant, MessageBar, MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout, MessageBarTitle, Select, Box, Skeleton, SkeletonItem, Step, StepStatus, Stepper, Tag, Text, TextTag, CardPreview, EmptyState};
use orbital_base_components::{BorderRadius, SkeletonItemSize, SpacingInset, StrokeWidth, ThemeColor};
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
                                        <a class="link-pseudobutton secondary" href="/config/servers/add/">
                                            <Icon icon=icondata::AiPlusOutlined class="link-pseudobutton-icon"/>
                                            "Add New Server"
                                        </a>
                                        <a class="link-pseudobutton secondary" href="/config/servers/import/">
                                            <Icon icon=icondata::BiImportRegular class="link-pseudobutton-icon"/>
                                            "Import Servers"
                                        </a>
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
