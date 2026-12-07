use leptos::attr::value;
use crate::server::site_config::{
    get_site_config, save_site_config, HmacKeyItem, SaveSiteConfig, SiteConfigDto,
};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::{AuthContext, AuthSession};
use orbital::components::{Button, ButtonAppearance, ButtonSize, Card, Field, Flex, FlexGap, Icon, Image, ImageConfig, ImageShape, Input, InputAppearance, InputBind, InputRule, Material, MaterialElevation, MaterialVariant, MessageBar, MessageBarActions, MessageBarBody, MessageBarIntent, MessageBarLayout, MessageBarTitle, Select, Tag, Text, TextTag};
use orbital_charts::{AxisDef, Gauge, GaugeLabel, PieChart, ScaleType, SeriesDef};
use crate::app::{use_app_bar_section, use_page_title};
use crate::components::aspira_overview_issues_summary::AspiraOverviewIssuesSummary;
use crate::components::icon_list_entry::IconListEntry;
use crate::components::site_configuration_overview_environment::SiteConfigurationOverviewEnvironment;
use crate::components::status_list_entry::StatusListEntry;

#[component]
pub fn SiteConfigurationOverview() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();

    let caller_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone().unwrap_or_default(),
        _ => String::new(),
    };

    let config_resource = Resource::new(caller_email, |email| get_site_config(email));
    let initialized = RwSignal::new(false);

    // Hydrate local form signals once initial DB config loads
    Effect::new(move |_| {
        if let Some(Ok(cfg)) = config_resource.get() {
            if !initialized.get_untracked() {
                //some_value.set(cfg.site_name);
                initialized.set(true);
            }
        }
    });

    fn market_share_pie_slices() -> SeriesDef {
        SeriesDef {
            id: "market_share".to_string(),
            label: Some("Market Share".to_string()),
            data: Some(vec![42.0, 28.0, 18.0, 12.0]),
            ..Default::default()
        }
    }

    fn market_share_x_axis() -> AxisDef {
        AxisDef {
            id: "categories".to_string(),
            scale_type: ScaleType::Band,
            data: Some(vec![
                "NA-NW01".to_string(),
                "NA-EA01".to_string(),
                "NA-MX".to_string(),
                "EU-IR01".to_string(),
            ]),
            ..Default::default()
        }
    }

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

                            <div class="content-flex-container">
                                <MessageBar intent=MessageBarIntent::Info layout=MessageBarLayout::Multiline class="message-bar-info-update">
                                    <MessageBarTitle>"An Aura Update is available"</MessageBarTitle>
                                    <MessageBarBody>"Aura v0.0.1 has been released. Please update immediately."</MessageBarBody>
                                    <MessageBarActions>
                                        <Button size=ButtonSize::Small>"Update Now"</Button>
                                    </MessageBarActions>
                                </MessageBar>

                                <Material variant=MaterialVariant::Frost elevation=MaterialElevation::Resting>
                                    <div style="padding: 16px;">
                                        <SiteConfigurationOverviewEnvironment />
                                    </div>
                                </Material>

                                <Material variant=MaterialVariant::Frost elevation=MaterialElevation::Resting>
                                    <div style="padding: 16px;">
                                        <AspiraOverviewIssuesSummary />
                                    </div>
                                </Material>

                                <Material variant=MaterialVariant::Frost elevation=MaterialElevation::Resting>
                                    <div style="padding: 16px;">
                                        <Gauge
                                         value=Some(85.0)
                                         value_max=100.0
                                         label=GaugeLabel::Text("Uptime".into())
                                         aria_value_text="85% Uptime"
                                         width=200.0
                                         height=200.0
                                     />
                                    </div>
                                </Material>

                                <Material variant=MaterialVariant::Frost elevation=MaterialElevation::Resting>
                                    <div style="padding: 16px;">
                                        <PieChart
                                         series=vec![market_share_pie_slices()]
                                         x_axis=vec![market_share_x_axis()]
                                         inner_radius="45%".to_string()
                                         padding_angle=2.0
                                         width=520.0
                                         height=320.0
                                     />
                                    </div>
                                </Material>
                            </div>

                    }.into_any(),
                    None => view! { <div /> }.into_any(),
                }}
            </Suspense>
    }
}
