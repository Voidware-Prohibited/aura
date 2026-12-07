use leptos::prelude::*;
use leptos::{component, view, IntoView};
use leptos::context::use_context;
use leptos_fluent::move_tr;
use orbital::components::{Card, CardContent, CardHeader, CardHeaderDescription, Carousel, CarouselSlide, CarouselStepper, CarouselViewport, Material, MessageBar, MessageBarBody, MessageBarIntent, MessageBarTitle, StatCard, StatCardVariant, Subtitle1, Tab, TabList, Title3};
use orbital::routes::RequireAuthenticated;
use orbital_base_components::CarouselStepperLayout;
use crate::app::{AppBarSection, AppBarTitle};

#[component]
pub fn HomePublic() -> impl IntoView {
    if let Some(title) = use_context::<AppBarTitle>() {
        title.set(move_tr!("nav-home"));
    }

    if let Some(section) = use_context::<AppBarSection>() {
        section.clear();
    }

    let selected_leaderboard = RwSignal::new("one".to_string());
    view! {
        <div style="display: flex; flex-direction: column; gap: 16px" class="content-flex-container">
            <div style="display: flex; flex-wrap: wrap; flex-direction: row; gap: 16px">
                <div style="display: inline-flex; flex-grow: 1">
                    <Material>
                        <Carousel default_active_index=0 wrap=true class="blog-carousel">
                            <CarouselViewport>
                                <CarouselSlide>
                                    <div class="orbital-carousel__slide-panel orbital-carousel__slide-panel--accent">
                                        <p class="orbital-carousel__slide-eyebrow">"Campaign"</p>
                                        <h3 class="orbital-carousel__slide-title">"Summer release"</h3>
                                        <p class="orbital-carousel__slide-body">"Inline steppers keep focus on the slide artwork."</p>
                                    </div>
                                </CarouselSlide>
                                <CarouselSlide>
                                    <div class="orbital-carousel__slide-panel">
                                        <p class="orbital-carousel__slide-eyebrow">"Update"</p>
                                        <h3 class="orbital-carousel__slide-title">"What's new"</h3>
                                        <p class="orbital-carousel__slide-body">"Navigate without leaving the hero canvas."</p>
                                    </div>
                                </CarouselSlide>
                            </CarouselViewport>
                            <CarouselStepper layout=CarouselStepperLayout::Inline />
                        </Carousel>
                    </Material>
                </div>
                <div class="leaderboard-widget">
                    <Material>
                        <span>"Leaderboard"</span>
                        <TabList selected_value=selected_leaderboard>
                            <Tab value="one">"Players"</Tab>
                            <Tab value="two">"Organizations"</Tab>
                        </TabList>
                        <div data-testid="tab-list-panel">
                            {move || if selected_leaderboard.get() == "one" { "Panel one" } else { "Panel two" }}
                        </div>
                    </Material>
                </div>
            </div>

            <div data-testid="home-card">
                <Card>
                    <CardHeader>
                        <Title3>"Public home"</Title3>
                        <CardHeaderDescription slot>
                            "Open /dashboard while signed out to see RequireAuthenticated. Sign in, then revisit."
                        </CardHeaderDescription>
                    </CardHeader>
                    <CardContent>
                        <a href="/dashboard" data-testid="goto-dashboard">"Go to protected dashboard →"</a>
                    </CardContent>
                </Card>
            </div>
        </div>

    }
}

#[component]
pub fn HomeAuthenticated() -> impl IntoView {
    if let Some(title) = use_context::<AppBarTitle>() {
        title.set(move_tr!("nav-dashboard"));
    }

    if let Some(section) = use_context::<AppBarSection>() {
        section.clear();
    }

    use crate::components::status_backend::StatusBackend;
    view! {
        <RequireAuthenticated>
            <div style="display: flex; flex-direction: column; gap: 16px" class="content-flex-container">
                <MessageBar intent=MessageBarIntent::Warning>
                    <MessageBarTitle>"Connection lost"</MessageBarTitle>
                    <MessageBarBody>"Check your network and try again."</MessageBarBody>
                </MessageBar>
                <Material>
                    <Carousel default_active_index=0 wrap=true>
                        <CarouselViewport>
                            <CarouselSlide>
                                <div class="orbital-carousel__slide-panel orbital-carousel__slide-panel--accent">
                                    <p class="orbital-carousel__slide-eyebrow">"Campaign"</p>
                                    <h3 class="orbital-carousel__slide-title">"Summer release"</h3>
                                    <p class="orbital-carousel__slide-body">"Inline steppers keep focus on the slide artwork."</p>
                                </div>
                            </CarouselSlide>
                            <CarouselSlide>
                                <div class="orbital-carousel__slide-panel">
                                    <p class="orbital-carousel__slide-eyebrow">"Update"</p>
                                    <h3 class="orbital-carousel__slide-title">"What's new"</h3>
                                    <p class="orbital-carousel__slide-body">"Navigate without leaving the hero canvas."</p>
                                </div>
                            </CarouselSlide>
                        </CarouselViewport>
                        <CarouselStepper layout=CarouselStepperLayout::Inline />
                    </Carousel>
                </Material>
                <div style="display: flex; flex-wrap: wrap; gap: 16px">
                    <StatCard
                        label="Active Sessions"
                        value=Signal::derive(|| "1,234".to_string())
                        icon=icondata::LuUsers
                    />
                    <StatCard
                         label="Success Rate"
                         value=Signal::derive(|| "98.5%".to_string())
                         variant=StatCardVariant::Success
                     />
                     <StatCard
                         label="Errors"
                         value=Signal::derive(|| "12".to_string())
                         variant=StatCardVariant::Danger
                     />
                     <StatCard
                         label="Warnings"
                         value=Signal::derive(|| "3".to_string())
                         variant=StatCardVariant::Warning
                     />
                </div>


                <div data-testid="dashboard-card">
                    <Card>
                        <CardHeader>
                            <Title3>"Protected dashboard"</Title3>
                            <CardHeaderDescription slot>
                                "Visible only when AuthSession::Authenticated. Theme/density prefs persist in localStorage."
                            </CardHeaderDescription>
                        </CardHeader>
                        <CardContent>
                            <Subtitle1>"Welcome — auth gate passed."</Subtitle1>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </RequireAuthenticated>
    }
}