use leptos::prelude::*;
use orbital::components::{Caption1, Divider, Flex, FlexAlign, FlexGap, FlexJustify};
use crate::components::language_switcher_small::{LanguageSwitcherSmall, LanguageSwitcherSmallProps};

#[component]
pub fn AspiraOverviewIssuesSummary(

) -> impl IntoView {
    view! {
        <div class="aspira-overview-issues-summary-widget" style="display: flex">
            <div class="aspira-overview-issues-summary-widget-rating" style="display: inline-flex">
                <span>A+</span>
            </div>
            <div class="aspira-overview-issues-summary-widget-details" style="display: inline-flex; flex-grow: 1">
                <ul class="overview-issues-list">
                    <li class="overview-issue">
                        <span>000 High-Priority Security Issues found</span> <a href="#" class="overview-issue-link">(Resolve)</a>
                    </li>
                    <li class="overview-issue">
                        <span>000 High-Priority Security Issues found</span> <a href="#" class="overview-issue-link">(Resolve)</a>
                    </li>
                    <li class="overview-issue">
                        <span>000 High-Priority Security Issues found</span> <a href="#" class="overview-issue-linkn">(Resolve)</a>
                    </li>
                    <li class="overview-issue">
                        <span>000 High-Priority Security Issues found</span> <a href="#" class="overview-issue-link">(Resolve)</a>
                    </li>
                </ul>
            </div>
        </div>
    }
}
