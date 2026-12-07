use super::nav_state::{MenuNode, UserRole};

pub fn build_nav_items() -> Vec<MenuNode> {
    vec![
        // Visible to everyone (even when logged out)
        // MenuNode {
        //     label_key: "nav-dashboard",
        //     href: Some("/dashboard/"),
        //     min_role: UserRole::Member,
        //     children: vec![],
        // },
        // Visible only to signed-in users (Member and above)
        MenuNode {
            label_key: "nav-live",
            href: Some("/live/"),
            min_role: UserRole::Member,
            children: vec![],
        },
        MenuNode {
            label_key: "nav-servers",
            href: Some("/servers/"),
            min_role: UserRole::Member,
            children: vec![],
        },
        MenuNode {
            label_key: "nav-moderation",
            href: Some("/moderation/"),
            min_role: UserRole::Member,
            children: vec![],
        },
        // // Parent dropdown: visible to Members, with Admin-only sub-items inside
        // MenuNode {
        //     label_key: "nav-infrastructure",
        //     href: None,
        //     min_role: UserRole::Member,
        //     children: vec![
        //         MenuNode {
        //             label_key: "nav-game-servers",
        //             href: Some("/servers/"),
        //             min_role: UserRole::Member,
        //             children: vec![],
        //         },
        //         MenuNode {
        //             label_key: "nav-site-config",
        //             href: Some("/config/"),
        //             min_role: UserRole::Member,
        //             children: vec![],
        //         },
        //         MenuNode {
        //             label_key: "servers",
        //             href: Some("/servers/"),
        //             min_role: UserRole::Member,
        //             children: vec![],
        //         },
        //         MenuNode {
        //             label_key: "nav-regions",
        //             href: None,
        //             min_role: UserRole::Member,
        //             children: vec![
        //                 MenuNode {
        //                     label_key: "nav-us-west",
        //                     href: Some("/regions/us-west"),
        //                     min_role: UserRole::Member,
        //                     children: vec![],
        //                 },
        //                 MenuNode {
        //                     label_key: "nav-eu-central",
        //                     href: Some("/regions/eu-central"),
        //                     min_role: UserRole::Admin,
        //                     children: vec![],
        //                 },
        //             ],
        //         },
        //     ],
        // },
        MenuNode {
            label_key: "nav-community",
            href: Some("/community/"),
            min_role: UserRole::Public,
            children: vec![],
        },
        MenuNode {
            label_key: "nav-blog",
            href: Some("/blog/"),
            min_role: UserRole::Public,
            children: vec![],
        },
        MenuNode {
            label_key: "nav-status",
            href: Some("/status/"),
            min_role: UserRole::Public,
            children: vec![],
        },
    ]
}
