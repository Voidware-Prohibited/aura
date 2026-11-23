use leptos::prelude::*;
use crate::api::check_backend_connection;

#[component]
pub fn StatusBackend() -> impl IntoView {
    let status_resource = Resource::new(|| (), |_| check_backend_connection());

    view! {
        <section class="dashboard-card">
            <div class="flex items-center justify-between">
                <h3>"API Backend Connection"</h3>
                <button on:click=move |_| status_resource.refetch()>
                    "Refresh"
                </button>
            </div>

            <Suspense fallback=move || view! { <p>"Checking HMAC connection..."</p> }>
                {move || {
                    status_resource.get().map(|result| match result {
                        Ok(status) if status.connected => view! {
                            <div class="status-ok">
                                <span>"● Connected"</span>
                                <small>{format!(" — {} ({})", status.endpoint, status.message)}</small>
                            </div>
                        }.into_any(),
                        Ok(status) => view! {
                            <div class="status-error">
                                <span>"● Disconnected"</span>
                                <small>{format!(" — {} ({})", status.endpoint, status.message)}</small>
                            </div>
                        }.into_any(),
                        Err(err) => view! {
                            <div class="status-error">
                                <span>"● Configuration Error"</span>
                                <small>{format!(" — {err}")}</small>
                            </div>
                        }.into_any(),
                    })
                }}
            </Suspense>
        </section>
    }
}
