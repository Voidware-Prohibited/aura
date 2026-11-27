use crate::entities::user::Role;
use crate::server::site_config::get_current_user_role;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use orbital::routes::RequireAuthenticated;
use orbital::{AuthContext, AuthSession};

#[component]
pub fn RequireRole(
    #[prop(default = Role::User)] min_role: Role,
    children: ChildrenFn,
) -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();
    let navigate = use_navigate();

    let user_email = move || match session.get() {
        AuthSession::Authenticated(user) => user.email.clone(),
        _ => None,
    };

    let role_resource = Resource::new(user_email, |maybe_email| async move {
        match maybe_email {
            Some(email) => get_current_user_role(email).await.map(Some),
            None => Ok(None),
        }
    });

    Effect::new(move |_| {
        if let Some(Ok(Some(role))) = role_resource.get() {
            if role < min_role {
                navigate("/dashboard", Default::default());
            }
        }
    });

    let stored_children = StoredValue::new(children);

    view! {
        <RequireAuthenticated>
            <RoleSuspenseGate
                role_resource=role_resource
                min_role=min_role
                stored_children=stored_children
            />
        </RequireAuthenticated>
    }
}

#[component]
fn RoleSuspenseGate(
    role_resource: Resource<Result<Option<Role>, ServerFnError>>,
    min_role: Role,
    stored_children: StoredValue<ChildrenFn>,
) -> impl IntoView {
    view! {
        <Suspense fallback=move || view! { <div class="orbital-skeleton">"Checking permissions..."</div> }>
            {move || match role_resource.get() {
                Some(Ok(Some(role))) if role >= min_role => {
                    stored_children.with_value(|c| c()).into_any()
                }
                Some(Ok(Some(_))) => {
                    view! { <div class="orbital-skeleton">"Redirecting..."</div> }.into_any()
                }
                _ => view! { <div /> }.into_any(),
            }}
        </Suspense>
    }
}
