use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use orbital::{
    AuthContext, AuthSession,
};
use orbital::components::{
    Button, ButtonAppearance, CounterBadge, Icon, Menu, MenuItem, MenuTrigger,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationCategory {
    Security,
    System,
    Message,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationSeverity {
    Debug,
    Information,
    Low,
    Medium,
    High,
    Severe,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationEntry {
    pub id: String,
    pub category: NotificationCategory,
    pub severity: NotificationSeverity,
    pub text: String,
    pub unread: bool,
    pub href: Option<String>,
}
#[component]
pub fn NotificationMenu(
    notifications: RwSignal<Vec<NotificationEntry>>,
) -> AnyView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();
    let navigate = use_navigate();

    let unread_count = move || {
        notifications
            .get()
            .iter()
            .filter(|n| n.unread)
            .count() as u32
    };

    view! {
        {move || {
            if !matches!(session.get(), AuthSession::Authenticated(_)) {
                return view! { <span /> }.into_any();
            }

            let navigate = navigate.clone();

            view! {
                <Menu on_select=move |selected_id: String| {
                    let mut target_href = None;

                    notifications.update(|list| {
                        if let Some(item) = list.iter_mut().find(|n| n.id == selected_id) {
                            item.unread = false;
                            target_href = item.href.clone();
                        }
                    });

                    if let Some(href) = target_href {
                        if href.starts_with("http://") || href.starts_with("https://") {
                            let _ = window().location().set_href(&href);
                        } else {
                            navigate(&href, Default::default());
                        }
                    }
                }>
                    <MenuTrigger slot>
                        <div aria-label="Notifications" style="display: inline-flex; align-items: center;">
                            {move || view! {
                                <CounterBadge count=unread_count() overflow_count=99>
                                    <Button
                                        appearance=ButtonAppearance::Subtle
                                        icon=icondata::AiBellOutlined
                                    />
                                </CounterBadge>
                            }}
                        </div>
                    </MenuTrigger>

                    <div style="max-height: 320px; width: 320px; overflow-y: auto; display: flex; flex-direction: column;">
                        {move || {
                            let items = notifications.get();
                            if items.is_empty() {
                                view! {
                                    <div style="padding: 16px; text-align: center; opacity: 0.7; font-size: 0.875rem;">
                                        "No notifications"
                                    </div>
                                }.into_any()
                            } else {
                                items
                                    .into_iter()
                                    .map(|item| {
                                        let category_icon = match item.category {
                                            NotificationCategory::Security => icondata::AiSafetyCertificateOutlined,
                                            NotificationCategory::System => icondata::AiSettingOutlined,
                                            NotificationCategory::Message => icondata::AiMessageOutlined,
                                        };

                                        view! {
                                            <MenuItem value=item.id.clone()>
                                                <div style="display: flex; align-items: flex-start; gap: 10px; padding: 4px 0; width: 100%;">
                                                    <span style="flex-shrink: 0; margin-top: 2px; display: inline-flex;">
                                                        <Icon icon=category_icon width="18px" height="18px" />
                                                    </span>
                                                    <span style=move || format!(
                                                        "display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; text-overflow: ellipsis; line-height: 1.35; font-size: 0.875rem; font-weight: {};",
                                                        if item.unread { "600" } else { "400" }
                                                    )>
                                                        {item.text}
                                                    </span>
                                                </div>
                                            </MenuItem>
                                        }
                                    })
                                    .collect_view()
                                    .into_any()
                            }
                        }}
                    </div>
                </Menu>
            }
            .into_any()
        }}
    }
        .into_any()
}
