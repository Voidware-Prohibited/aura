use leptos::attr::width;
use leptos::prelude::*;
use orbital::components::{Material, MaterialElevation, MaterialVariant,};

#[component]
pub fn UserPrefs() -> impl IntoView {
    let selected = RwSignal::new(None::<String>);
    let open = RwSignal::new(vec![] as Vec<String>);
    view! {
        <div data-testid="material-preview" style="width: 100%;">
            <Material variant=MaterialVariant::Solid elevation=MaterialElevation::Flat>
                <div style="padding: 16px;">"Surface content"</div>
            </Material>
        </div>
    }
}