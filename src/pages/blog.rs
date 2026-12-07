use leptos::prelude::*;
use leptos_fluent::{move_tr, tr};
use orbital::components::{Carousel, CarouselSlide, CarouselStepper, CarouselViewport, Input, InputAppearance, List, ListItem, Material};
use orbital_base_components::{CarouselStepperLayout, ListSelectionMode};
use crate::app::use_page_title;

#[component]
pub fn BlogExcerpt() -> impl IntoView {
    view! {
        <Material>
            <div class="blog-excerpt">
                <div class="blog-excerpt-background-container">
                    <h4 class="blog-excerpt-title">"Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur."</h4>
                    <h5 class="blog-excerpt-subtitle">"Lorem ipsum dolor sit amet consectetur adipiscing elit. Quisque faucibus ex sapien vitae pellentesque sem placerat."</h5>
                    <div class="blog-excerpt-tags">"Tags"</div>
                </div>
                <div class="blog-excerpt-content-container">
                    <p>"October 31th 2026"</p>
                    <a href="#" class="blog-excerpt-author">"Author/Team Name Credit"</a>
                    <p class="blog-excerpt-text-excerpt">"Lorem ipsum dolor sit amet consectetur adipiscing elit. Sapien vitae pellentesque sem placerat in id cursus. Duis convallis tempus leo eu aenean sed diam. Vivamus fringilla lacus nec metus bibendum egestas iaculis. Lacinia integer nunc posuere ut hendrerit semper vel. Sociosqu ad litora torquent per conubia nostra inceptos. Natoque penatibus et magnis dis parturient montes nascetur. Rhoncus eros lobortis nulla molestie mattis scelerisque maximus. Phasellus non purus est efficitur laoreet mauris pharetra. Risus blandit quis suspendisse aliquet nisi sodales consequat. Neque at luctus nibh finibus facilisis dapibus etiam."</p>
                    <a href="" class="blog-excerpt-read-more-link">"Read More"</a>
                </div>
            </div>
        </Material>

    }
}

#[component]
pub fn BlogIndex(
    // #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use_page_title(tr!("nav-blog"));

    let search_value = RwSignal::new(String::new());

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-blog"));
    });
    view! {
        <div style="display: flex; gap: 16px" class="content-flex-container">
            <div style="display: flex; gap: 16px">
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
            <div style="display: flex; gap: 16px; flex-direction: row">
                <div style="max-width: 240px;">
                    <div>
                        <Material>
                            <Input bind=search_value appearance=InputAppearance::with_placeholder("Enter name") />
                            <List selection_mode=ListSelectionMode::Single>
                                <ListItem selected=true>"All"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                            </List>
                        </ Material>
                    </div>
                </div>
                <div style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn BlogPost(
    // #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use_page_title(tr!("nav-blog"));

    let search_value = RwSignal::new(String::new());

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-blog"));
    });
    view! {
        <div style="display: flex; flex-direction: column ; gap: 16px">
            <Material>
                <div class="blog-excerpt">
                    <div class="blog-excerpt-background-container">
                        <h4 class="blog-excerpt-title">"Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur."</h4>
                        <h5 class="blog-excerpt-subtitle">"Lorem ipsum dolor sit amet consectetur adipiscing elit. Quisque faucibus ex sapien vitae pellentesque sem placerat."</h5>
                    </div>
                </div>
            </Material>
            <div style="display: flex; gap: 16px">
                <div style="max-width: 240px;">
                    <div>
                        <Material>
                            <Input bind=search_value appearance=InputAppearance::with_placeholder("Enter name") />
                            <List selection_mode=ListSelectionMode::Single>
                                <ListItem selected=true>"All"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                            </List>
                        </ Material>
                    </div>
                </div>
                <div style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                    <Material>
                        "posts"
                    </Material>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn BlogCategory(
    // #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use_page_title(tr!("nav-blog"));

    let search_value = RwSignal::new(String::new());

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-blog"));
    });
    view! {
        <div style="display: flex; flex-direction: column ; gap: 16px">
            <div style="display: flex; gap: 16px">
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
            </div>
            <div style="display: flex; gap: 16px">
                <div style="max-width: 240px;">
                    <div>
                        <Material>
                            <Input bind=search_value appearance=InputAppearance::with_placeholder("Enter name") />
                            <List selection_mode=ListSelectionMode::Single>
                                <ListItem selected=true>"All"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                            </List>
                        </ Material>
                    </div>
                </div>
                <div style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn BlogSearch(
    // #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use_page_title(tr!("nav-blog"));

    let search_value = RwSignal::new(String::new());

    // Optional: Re-update on client if language changes
    Effect::new(move |_| {
        use_page_title(tr!("nav-blog"));
    });
    view! {
        <div style="display: flex; flex-direction: column ; gap: 16px">
            <div style="display: flex; gap: 16px">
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
            </div>
            <div style="display: flex; gap: 16px">
                <div style="max-width: 240px;">
                    <div>
                        <Material>
                            <Input bind=search_value appearance=InputAppearance::with_placeholder("Enter name") />
                            <List selection_mode=ListSelectionMode::Single>
                                <ListItem selected=true>"All"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                                <ListItem>"Other"</ListItem>
                            </List>
                        </ Material>
                    </div>
                </div>
                <div style="display: flex; flex-direction: column; flex-grow: 1; gap: 16px">
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                    <BlogExcerpt />
                </div>
            </div>
        </div>
    }
}