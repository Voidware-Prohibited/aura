use leptos::prelude::*;
use orbital_primitives::Switch;
use orbital_theme::{set_density, Density, Theme};

#[component]
pub fn DensitySwitcher(density: RwSignal<Theme>) -> impl IntoView {
    let compact = RwSignal::new(density.get_untracked().options.density == Density::Compact);

    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        compact.set(density.with(|t| t.options.density == Density::Compact));
    });

    #[cfg(feature = "hydrate")]
    Effect::new(move |prev: Option<bool>| {
        let is_compact = compact.get();
        if prev.is_some() && prev != Some(is_compact) {
            set_density(
                density,
                if is_compact {
                    Density::Compact
                } else {
                    Density::Default
                },
            );
        }
        is_compact
    });

    view! {
        <div data-testid="theme-compact-toggle">
            <Switch bind=compact label="Compact" />
        </div>
    }
}
