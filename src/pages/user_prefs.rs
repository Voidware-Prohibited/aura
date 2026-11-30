use leptos::attr::{value, width};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::components::{Field, Input, InputAppearance, Material, MaterialElevation, MaterialVariant};

#[component]
pub fn UserPrefs() -> impl IntoView {
    let display_name = RwSignal::new(String::new());
    view! {
        <div class="orbital-container max-w-3xl mx-auto p-6 space-y-8">
            <h2 class="orbital-heading text-2xl font-bold" style="margin-top: 0;">
                {move || tr!("config-general-heading")}
            </h2>

            <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
                <Field label="Display name">
                    <Input
                        bind=display_name
                        appearance=InputAppearance::with_placeholder("Jane Doe")
                    />
                </Field>
            </Suspense>
        </div>
    }
}