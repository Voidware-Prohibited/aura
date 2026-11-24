use leptos::prelude::*;
use orbital::AuthSession;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UserRole {
    Public = 0,
    Member = 1,
    Moderator = 2,
    Admin = 3,
}

impl UserRole {
    /// Maps Orbital's AuthSession into the user's highest effective role
    pub fn from_session(session: &AuthSession) -> Self {
        match session {
            AuthSession::Anonymous(_) => Self::Public,
            AuthSession::Authenticated(user) => user
                .roles
                .iter()
                .map(|r| match r.to_ascii_lowercase().as_str() {
                    "admin" | "superadmin" => Self::Admin,
                    "moderator" | "mod" | "staff" => Self::Moderator,
                    _ => Self::Member,
                })
                .max()
                .unwrap_or(Self::Member),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MenuNode {
    /// Fluent translation key (e.g., "nav-dashboard")
    pub label_key: &'static str,
    pub href: Option<&'static str>,
    pub min_role: UserRole,
    pub children: Vec<MenuNode>,
}

#[derive(Clone, Copy)]
pub struct AppNavState {
    pub is_open: RwSignal<bool>,
    // pub items: StoredValue<Vec<MenuNode>>,
    pub visible_items: Memo<Vec<MenuNode>>,
}

#[component]
pub fn AppNavProvider(items: Vec<MenuNode>, children: Children) -> impl IntoView {
    let auth = expect_context::<orbital::AuthContext>();
    let session = auth.session();
    let all_items = StoredValue::new(items);

    let visible_items = Memo::new(move |_| {
        let current_role = UserRole::from_session(&session.get());
        filter_nodes(&all_items.get_value(), current_role)
    });

    provide_context(AppNavState {
        is_open: RwSignal::new(false),
        visible_items,
    });

    children()
}

/// Recursively filters nodes by `min_role` and prunes empty parent dropdowns
fn filter_nodes(nodes: &[MenuNode], current_role: UserRole) -> Vec<MenuNode> {
    nodes
        .iter()
        .filter(|node| current_role >= node.min_role)
        .filter_map(|node| {
            if node.children.is_empty() {
                Some(node.clone())
            } else {
                let filtered_children = filter_nodes(&node.children, current_role);
                // Hide parent dropdowns if none of their children are accessible
                if filtered_children.is_empty() && node.href.is_none() {
                    None
                } else {
                    Some(MenuNode {
                        children: filtered_children,
                        ..node.clone()
                    })
                }
            }
        })
        .collect()
}