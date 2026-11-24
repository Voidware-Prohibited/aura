use leptos::prelude::*;
use orbital::components::{Button, ButtonAppearance};
use orbital_theme::{set_theme_mode, Theme, ThemeMode};

#[component]
pub fn ThemeSwitcher(theme: RwSignal<Theme>) -> impl IntoView {
    let is_dark = move || theme.with(|t| t.mode == ThemeMode::Dark);

    let toggle_theme = Callback::new(move |_| {
        let next_mode = if is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        set_theme_mode(theme, next_mode);
    });

    view! {
        <div data-testid="theme-dark-toggle">
            <Button
                appearance=ButtonAppearance::Subtle
                on_click=toggle_theme
                attr:aria-label=move || {
                    if is_dark() {
                        "Switch to light mode"
                    } else {
                        "Switch to dark mode"
                    }
                }
            >
                {move || {
                    if is_dark() {
                        // Sun SVG shown in dark mode (to switch to light mode)
                        view! {
                            <svg
                                width="18"
                                height="18"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                aria-hidden="true"
                            >
                                <circle cx="12" cy="12" r="4" />
                                <path d="M12 2v2" />
                                <path d="M12 20v2" />
                                <path d="m4.93 4.93 1.41 1.41" />
                                <path d="m17.66 17.66 1.41 1.41" />
                                <path d="M2 12h2" />
                                <path d="M20 12h2" />
                                <path d="m6.34 17.66-1.41 1.41" />
                                <path d="m19.07 4.93-1.41 1.41" />
                            </svg>
                        }
                        .into_any()
                    } else {
                        // Moon SVG shown in light mode (to switch to dark mode)
                        view! {
                            <svg
                                width="18"
                                height="18"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                aria-hidden="true"
                            >
                                <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
                            </svg>
                        }
                        .into_any()
                    }
                }}
            </Button>
        </div>
    }
}
