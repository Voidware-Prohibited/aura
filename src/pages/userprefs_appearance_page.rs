use leptos::attr::{value, width};
use leptos::prelude::*;
use leptos_fluent::tr;
use orbital::components::{Field, Input, InputAppearance, Material, MaterialElevation, MaterialVariant, Select};
use orbital_theme::Theme;
use crate::components::density_switcher::DensitySwitcher;
use crate::components::language_switcher::LanguageSwitcher;
use crate::components::theme_switcher::ThemeSwitcher;

#[component]
pub fn UserPrefsAppearancePage() -> impl IntoView {
    let theme = expect_context::<RwSignal<Theme>>();
    let units_value = RwSignal::new(String::new());
    view! {
        <div class="orbital-container max-w-3xl mx-auto p-6 space-y-8">
            <h2 class="orbital-heading text-2xl font-bold" style="margin-top: 0;">
                {move || tr!("user-prefs-appearance-title")}
            </h2>

            <Suspense fallback=move || view! { <div class="orbital-skeleton">"Loading..."</div> }>
                <Field label="Language">
                    <LanguageSwitcher />
                </Field>
                <Field label="Units">
                    <Select bind=units_value>
                        <option value="metric">"Metric"</option>
                        <option value="imperial">"Imperial"</option>
                    </Select>
                </Field>
                <Field label="Density">
                    <DensitySwitcher density=theme />
                </Field>
                <Field label="Default Mode">
                    <ThemeSwitcher theme=theme />
                </Field>
            </Suspense>
        </div>
    }
}