use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use orbital::{
    AuthContext, AuthSession,
};
use orbital::components::{
    Button, ButtonAppearance, CounterBadge, Icon, Menu, MenuItem,
    MenuTrigger,
};
use crate::components::notification_menu::NotificationSeverity;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageCategory {
    System,
    User,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessageSeverity {
    Debug,
    Information,
    Low,
    Medium,
    High,
    Severe,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageEntry {
    pub id: String,
    pub category: MessageCategory,
    pub severity: MessageSeverity,
    pub subject: String,
    pub excerpt: String,
    pub unread: bool,
    pub href: Option<String>,
}

#[component]
pub fn MessageMenu(messages: RwSignal<Vec<MessageEntry>>) -> AnyView {
    let auth = expect_context::<AuthContext>();
    let session = auth.session();
    let navigate = use_navigate();

    let unread_count = move || {
        messages
            .get()
            .iter()
            .filter(|m| m.unread)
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

                    messages.update(|list| {
                        if let Some(item) = list.iter_mut().find(|m| m.id == selected_id) {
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
                        <div aria-label="Messages" style="display: inline-flex; align-items: center;">
                            {move || view! {
                                <CounterBadge count=unread_count() overflow_count=99>
                                    <Button
                                        appearance=ButtonAppearance::Subtle
                                        icon=icondata::OcMailLg
                                    />
                                </CounterBadge>
                            }}
                        </div>
                    </MenuTrigger>

                <div style="max-height: 320px; width: 320px; max-width: 100%; overflow-y: auto; overflow-x: hidden; box-sizing: border-box; display: flex; flex-direction: column;">
                    <div>
                        <div style="display: inline-flex; padding: 8px; gap: 16px">
                           <a class="link-pseudobutton" href="/user/messages/"><Icon icon=icondata::LuMailbox class="link-pseudobutton-icon"/> Messages</a> <a class="link-pseudobutton" href="/user/messages/"><Icon icon=icondata::OcUnreadLg class="link-pseudobutton-icon"/> Unread (000)</a>
                        </div>
                    </div>
                    <div style="max-height: 320px; width: 320px; max-width: 100%; overflow-y: auto; overflow-x: hidden; box-sizing: border-box; display: flex; flex-direction: column;">
                    {move || {
                        let items = messages.get();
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
                                        MessageCategory::System => icondata::AiSettingOutlined,
                                        MessageCategory::User => icondata::AiUserOutlined,
                                    };

                                    view! {
                                        <MenuItem value=item.id.clone()>
                                                <div style="display: flex; align-items: flex-start; gap: 10px; padding: 4px 0; width: 100%; min-width: 0;">
                                                    // Category icon on the left
                                                    <span style="flex-shrink: 0; margin-top: 2px; display: inline-flex;">
                                                        <Icon icon=category_icon width="18px" height="18px" />
                                                    </span>

                                                    // 2-line column: Subject (line 1) + Excerpt (line 2)
                                                    <div style="display: flex; flex-direction: column; min-width: 0; flex: 1;">
                                                        <span style=move || format!(
                                                            "white-space: nowrap; overflow: hidden; text-overflow: ellipsis; line-height: 1.35; font-size: 0.875rem; font-weight: {};",
                                                            if item.unread { "600" } else { "500" }
                                                        )>
                                                            {item.subject}
                                                        </span>
                                                        <span style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis; line-height: 1.35; font-size: 0.8rem; opacity: 0.75;">
                                                            {item.excerpt}
                                                        </span>
                                                    </div>
                                                </div>
                                            </MenuItem>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </div>
            </div>

                </Menu>
            }
            .into_any()
        }}
    }
        .into_any()
}
