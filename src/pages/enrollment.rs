use crate::components::enrollment_wizard::EnrollmentWizard;
use leptos::prelude::*;

#[component]
pub fn EnrollmentPage() -> impl IntoView {
    view! {
        <section class="page-node-enrollment">
            <h1>"Enroll Game Server Node"</h1>
            <EnrollmentWizard />
        </section>
    }
}
