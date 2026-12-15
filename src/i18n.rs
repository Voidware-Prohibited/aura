use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Deref;
use std::str::FromStr;

use fluent_bundle::FluentValue;
use fluent_templates::Loader;
use leptos::prelude::*;
pub use leptos_fluent::{Language, leptos_fluent};
use unic_langid::LanguageIdentifier;

use crate::models::localization::COMBINED_TRANSLATIONS;

#[derive(Clone, Copy)]
pub struct DbFirstI18n {
    inner: leptos_fluent::I18n,
    db_version: Option<RwSignal<u64>>,
}

impl Deref for DbFirstI18n {
    type Target = leptos_fluent::I18n;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DbFirstI18n {
    pub fn tr(&self, text_id: &str) -> String {
        if let Some(v) = self.db_version {
            v.track(); // Subscribe reactive callers to DB translation updates
        }
        let lang_str = self.inner.language.get().id;
        let lang = LanguageIdentifier::from_str(lang_str)
            .unwrap_or_else(|_| unic_langid::langid!("en-US"));
        COMBINED_TRANSLATIONS.lookup_complete(&lang, text_id, None)
    }

    pub fn tr_with_args<'a>(
        &self,
        text_id: &str,
        args: &HashMap<Cow<'static, str>, FluentValue<'a>>,
    ) -> String {
        if let Some(v) = self.db_version {
            v.track();
        }
        let lang_str = self.inner.language.get().id;
        let lang = LanguageIdentifier::from_str(lang_str)
            .unwrap_or_else(|_| unic_langid::langid!("en-US"));
        COMBINED_TRANSLATIONS.lookup_complete(&lang, text_id, Some(args))
    }
}

pub fn expect_i18n() -> DbFirstI18n {
    DbFirstI18n {
        inner: expect_context::<leptos_fluent::I18n>(),
        db_version: use_context::<RwSignal<u64>>(),
    }
}

pub fn use_i18n() -> Option<DbFirstI18n> {
    use_context::<leptos_fluent::I18n>().map(|inner| DbFirstI18n {
        inner,
        db_version: use_context::<RwSignal<u64>>(),
    })
}

#[macro_export]
macro_rules! tr {
    ($text_id:expr $(,)?) => {
        $crate::i18n::expect_i18n().tr($text_id)
    };
    ($text_id:expr, { $($key:expr => $val:expr),* $(,)? } $(,)?) => {{
        let mut args = std::collections::HashMap::new();
        $(
            args.insert(
                std::borrow::Cow::Borrowed($key),
                fluent_bundle::FluentValue::from($val),
            );
        )*
        $crate::i18n::expect_i18n().tr_with_args($text_id, &args)
    }};
}

#[macro_export]
macro_rules! move_tr {
    ($text_id:expr $(,)?) => {
        move || $crate::tr!($text_id)
    };
    ($text_id:expr, { $($key:expr => $val:expr),* $(,)? } $(,)?) => {
        move || $crate::tr!($text_id, { $($key => $val),* })
    };
}

pub use crate::{move_tr, tr};
