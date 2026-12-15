use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use fluent_templates::{Loader, StaticLoader, static_loader};
use unic_langid::LanguageIdentifier;


// 1. Keep your existing compile-time FTL loader
static_loader! {
    pub static FTL_TRANSLATIONS = {
        locales: "./locales",
        fallback_language: "en-US",
    };
}

// 2. Shared runtime store: lang_code -> (key -> rendered/raw fluent string)
// Updated on SSR request / client hydration / UI save
pub static DB_TRANSLATIONS: RwLock<Option<HashMap<String, HashMap<String, String>>>> =
    RwLock::new(None);

pub struct DbFirstLoader;

impl DbFirstLoader {
    fn lookup_db<'a>(
        &self,
        lang: &LanguageIdentifier,
        text_id: &str,
        args: Option<&HashMap<Cow<'static, str>, fluent_bundle::FluentValue<'a>>>,
    ) -> Option<String> {
        let guard = DB_TRANSLATIONS.read().ok()?;
        let store = guard.as_ref()?;
        let lang_str = lang.to_string();

        // Try exact language first, then fallback language (e.g., "en")
        let template = store
            .get(&lang_str)
            .and_then(|m| m.get(text_id))
            .or_else(|| store.get("en").and_then(|m| m.get(text_id)))?;

        // Fast path when there are no interpolation arguments
        if args.is_none() {
            return Some(template.clone());
        }

        // Format with FluentBundle if $args are passed
        let ftl_source = format!("{text_id} = {template}");
        let res = FluentResource::try_new(ftl_source).ok()?;
        let mut bundle = FluentBundle::new(vec![lang.clone()]);
        bundle.add_resource(res).ok()?;
        let msg = bundle.get_message(text_id)?;
        let pattern = msg.value()?;

        let mut fluent_args = FluentArgs::new();
        if let Some(map) = args {
            for (k, v) in map {
                fluent_args.set(k.as_ref(), v.clone());
            }
        }
        let mut errors = vec![];
        Some(bundle.format_pattern(pattern, Some(&fluent_args), &mut errors).into_owned())
    }
}

impl Loader for DbFirstLoader {
    fn lookup_complete(
        &self,
        lang: &LanguageIdentifier,
        text_id: &str,
        args: Option<&HashMap<Cow<'static, str>, fluent_bundle::FluentValue<'_>>>,
    ) -> String {
        if let Some(val) = self.lookup_db(lang, text_id, args) {
            return val;
        }
        FTL_TRANSLATIONS.lookup_complete(lang, text_id, args)
    }

    fn try_lookup_complete(
        &self,
        lang: &LanguageIdentifier,
        text_id: &str,
        args: Option<&HashMap<Cow<'static, str>, fluent_bundle::FluentValue<'_>>>,
    ) -> Option<String> {
        if let Some(val) = self.lookup_db(lang, text_id, args) {
            return Some(val);
        }
        FTL_TRANSLATIONS.try_lookup_complete(lang, text_id, args)
    }

    fn locales(&self) -> Box<dyn Iterator<Item = &LanguageIdentifier> + '_> {
        FTL_TRANSLATIONS.locales()
    }
}


pub static COMBINED_TRANSLATIONS: DbFirstLoader = DbFirstLoader;
