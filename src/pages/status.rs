use leptos::prelude::*;
use orbital::components::{Card, CardContent, CardHeader, CardHeaderDescription, Subtitle1, Title3};

#[component]
pub fn Status() -> impl IntoView {
    use crate::components::status_backend::StatusBackend;
    view! {
        <div data-testid="dashboard-card">
            <StatusBackend />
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
    }
}