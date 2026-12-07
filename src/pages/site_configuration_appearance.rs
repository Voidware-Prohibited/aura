use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, save_site_config, HmacKeyItem, SaveSiteConfig, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{BorderRadius, Button, ButtonAppearance, Color, ColorPicker, Field, Flex, FlexGap, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule, Select, SpacingInset, ThemeColor, Box, EmptyState, EMPTYSTATE_SAD_DOG_ILLUSTRATION, Upload, UploadConfig, UploadDragger, Checkbox, Caption2};
use orbital_base_components::{Handler, UploadFileList};
use crate::app::use_page_title;

#[component]
pub fn SiteConfigurationAppearance() -> impl IntoView {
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


    let value = RwSignal::new(String::new());
    let theme_value = RwSignal::new(String::new());
    let theme_primary_color_value = RwSignal::new(Color::default());
    let theme_accent_color_value = RwSignal::new(Color::default());
    let theme_primary_surface_color_value = RwSignal::new(Color::default());
    let theme_secondary_surface_color_value = RwSignal::new(Color::default());
    let theme_default_mode_value = RwSignal::new(String::new());
    let theme_default_density_value = RwSignal::new(String::new());
    let enable_custom_background_value = RwSignal::new(true);

    use_page_title(tr!("nav-site-configuration-appearance"));

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-site-configuration-appearance"));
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
                        <form class="space-y-8">
                            // GENERAL SECTION

                            // THEME SECTION
                            <section class="orbital-card p-6 space-y-4">
                                <h3 class="text-lg font-semibold border-b pb-2">
                                    {move || tr!("config-theme-heading")}
                                </h3>

                                <div style="display: flex; flex-wrap: wrap">
                                    <div style="display: inline-flex; flex-grow: 1">
                                        <Field label="Theme">
                                            <Select bind=theme_value>
                                                <option value="default">"Default"</option>
                                                <option value="target-vector">"Target Vector"</option>
                                                <option value="chrome-ronin">"Chrome Ronin"</option>
                                            </Select>
                                        </Field>
                                    </div>
                                    <div style="display: inline-flex">
                                        <Field label="Variant">
                                            <Select bind=theme_value>
                                                <option value="default">"Standard"</option>
                                                <option value="default">"High Contrast"</option>
                                                <option value="target-vector">"Deuteranopia"</option>
                                                <option value="chrome-ronin">"Protanopia"</option>
                                                <option value="chrome-ronin">"Tritanopia"</option>
                                            </Select>
                                        </Field>
                                    </div>
                                </div>

                                <div style="display: flex; flex-wrap: wrap">
                                    <div style="display: inline-flex; height: 270px">
                                        <Box
                                            width="480px"
                                            margin=SpacingInset::all_l()
                                            padding=SpacingInset::all_m()
                                            foreground=ThemeColor::NeutralForeground1
                                            border_color=ThemeColor::NeutralStroke1
                                            radius=BorderRadius::Medium
                                            border_style="dashed"
                                        >
                                            <EmptyState
                                                 message="No items found"
                                                 illustration_src=EMPTYSTATE_SAD_DOG_ILLUSTRATION
                                                 illustration_alt="Sad dog with a tear"
                                             />
                                        </Box>
                                    </div>
                                    <div>
                                        <Field label="Primary color">
                                            <ColorPicker bind=theme_primary_color_value />
                                        </Field>
                                        <Field label="Accent color">
                                            <ColorPicker bind=theme_accent_color_value />
                                        </Field>
                                        <Field label="Primary Surface color">
                                            <ColorPicker bind=theme_primary_surface_color_value />
                                        </Field>
                                        <Field label="Secondary Surface color">
                                            <ColorPicker bind=theme_secondary_surface_color_value />
                                        </Field>
                                    </div>
                                </div>

                                <div data-testid="checkbox-preview">
                                    <Checkbox checked=enable_custom_background_value label="Use Background Image" />
                                </div>
                                <div style="display: inline-flex; flex-wrap: wrap">
                                    <div style="display: inline-flex; flex-direction: column">
                                        <div data-testid="image-rounded" style="display: block">
                                            <Field label="Background Image">
                                                <Select bind=theme_value>
                                                    <option value="default">"Standard"</option>
                                                    <option value="default">"High Contrast"</option>
                                                    <option value="target-vector">"Deuteranopia"</option>
                                                    <option value="chrome-ronin">"Protanopia"</option>
                                                    <option value="chrome-ronin">"Tritanopia"</option>
                                                </Select>
                                            </Field>
                                            <Field label="Background Style">
                                                <Select bind=theme_value>
                                                    <option value="default">"Cover"</option>
                                                    <option value="default">"Repeat XY"</option>
                                                    <option value="target-vector">"Repeat X"</option>
                                                    <option value="chrome-ronin">"Repeat Y"</option>
                                                </Select>
                                            </Field>
                                        </div>
                                        <div data-testid="image-rounded" style="display: block">
                                            <Field label="Preview">
                                                <Image config=ImageConfig::framed(
                                                    "https://picsum.photos/80",
                                                    "Rounded thumbnail",
                                                    "240px",
                                                    "135px",
                                                ).with_shape(ImageShape::Rounded) />
                                            </Field>
                                        </div>
                                    </div>
                                    <div style="display: inline-flex">
                                        <div data-testid="upload-dragger" style="width: 100%; max-width: 420px;">
                                            <Field label="Custom Background">
                                                <Upload config=UploadConfig::default() on_change=Handler::on(|_files: UploadFileList| {})>
                                                    <UploadDragger>
                                                        <div><Caption2>"Drop files here or click"</Caption2></div>
                                                        <Button appearance=ButtonAppearance::Secondary>"Upload Image"</Button>
                                                    </UploadDragger>
                                                </Upload>
                                            </Field>
                                        </div>
                                    </div>
                                </div>

                                <Flex gap=FlexGap::Medium>
                                    <div data-testid="image-rounded">
                                        <Field label="Glyph">
                                            <Image config=ImageConfig::framed(
                                                "https://picsum.photos/80",
                                                "Rounded thumbnail",
                                                "72px",
                                                "72px",
                                            ).with_shape(ImageShape::Rounded) />
                                        </Field>
                                    </div>
                                    <div data-testid="upload-dragger" style="width: 100%; max-width: 420px;">
                                        <Upload config=UploadConfig::default() on_change=Handler::on(|_files: UploadFileList| {})>
                                            <UploadDragger>
                                                <Button appearance=ButtonAppearance::Primary>"Browse files"</Button>
                                            </UploadDragger>
                                        </Upload>
                                    </div>
                                    <div data-testid="image-rounded">
                                        <Field label="Favicon">
                                            <Image config=ImageConfig::framed(
                                                "https://picsum.photos/80",
                                                "Rounded thumbnail",
                                                "48px",
                                                "48px",
                                            ).with_shape(ImageShape::Rounded) />
                                        </Field>
                                    </div>
                                    <div data-testid="upload-dragger" style="width: 100%; max-width: 420px;">
                                        <Upload config=UploadConfig::default() on_change=Handler::on(|_files: UploadFileList| {})>
                                            <UploadDragger>
                                                <Button appearance=ButtonAppearance::Primary>"Browse files"</Button>
                                            </UploadDragger>
                                        </Upload>
                                    </div>
                                </Flex>
                                <div style="display: flex; margin: 8px 0;">
                                    <div style="flex-grow: 1;">
                                    </div>
                                    <div>
                                        <Button appearance=ButtonAppearance::Primary>
                                            "Save"
                                        </Button>
                                    </div>

                                </div>
                        </section>

                        <section class="orbital-card p-6 space-y-4">
                                <h3 class="text-lg font-semibold border-b pb-2">
                                    {move || tr!("config-theme-heading")}
                                </h3>

                                <Field label="Default Mode (Dark/Light)">
                                        <Select bind=theme_default_mode_value>
                                            <option value="light">"Light Mode"</option>
                                            <option value="dark">"Dark Mode"</option>
                                        </Select>
                                </Field>

                                <Field label="Default Content Density">
                                        <Select bind=theme_default_density_value>
                                            <option value="regular">"Regular"</option>
                                            <option value="compact">"Compact"</option>
                                        </Select>
                                </Field>
                            </section>
                        </form>
                    }.into_any(),
                    None => view! { <div /> }.into_any(),
                }}
            </Suspense>
        </div>
    }
}
