mod english;
mod finnish;
mod french;
mod german;
mod greek;
mod hungarian;
mod italian;
mod japanese;
mod spanish;
mod tibetan;
mod burmese;
mod vietnamese;

use crate::i18n::Language;
use crate::ui::state::{
    SKILL_KEYS, COUNTRY_KEYS, LANGUAGE_KEYS, COMPANY_KEYS, CERTIFICATE_KEYS,
    JOB_ROLE_KEYS, PROJECT_KEYS, TOOL_KEYS, MAIN_CHARS_KEYS,
};
use english::EnglishUi;
use finnish::FinnishUi;
use french::FrenchUi;
use german::GermanUi;
use greek::GreekUi;
use hungarian::HungarianUi;
use italian::ItalianUi;
use japanese::JapaneseUi;
use spanish::SpanishUi;
use tibetan::TibetanUi;
use burmese::BurmeseUi;
use vietnamese::VietnameseUi;

const WORKPLACE_KEYS: &[&str] = &[
    "wk_mol", "wk_bako", "wk_teamcom", "wk_vilati", "wk_mediso",
    "wk_bosch", "wk_porsche", "wk_sigmatek", "wk_bitnok", "wk_telekom", "wk_freelancer",
];

const EXPERTISE_KEYS: &[&str] = &[
    "ex_admin", "ex_c_win", "ex_c_embedded", "ex_cpp_win", "ex_cpp_linux",
    "ex_csharp", "ex_sql", "ex_multimedia", "ex_system_design",
    "ex_project_mgmt", "ex_leading", "ex_manual_test", "ex_auto_testing",
    "ex_auto_test_dev", "ex_test_mgmt",
];

const ROLE_KEYS: &[&str] = &["szm", "po", "tm", "mt", "ca", "ic"];

/// Trait for UI internationalized strings
pub trait UiI18n {
    // Tab labels
    fn tab_profile(&self) -> &'static str;
    fn tab_filter(&self) -> &'static str;
    fn tab_display(&self) -> &'static str;

    // Profile tab
    fn profile_name(&self) -> &'static str;
    fn profile_subtitle(&self) -> &'static str;
    fn profile_title(&self) -> &'static str;
    fn profile_location(&self) -> &'static str;
    fn profile_email(&self) -> &'static str;
    fn profile_phone_hu(&self) -> &'static str;
    fn profile_phone_at(&self) -> &'static str;

    // Filter tab section headers
    fn section_skills(&self) -> &'static str;
    fn section_countries(&self) -> &'static str;
    fn section_languages(&self) -> &'static str;
    fn section_companies(&self) -> &'static str;
    fn section_certificates(&self) -> &'static str;
    fn filter_select_all(&self) -> &'static str;
    fn filter_clear_all(&self) -> &'static str;

    // Sankey-based filter sections
    fn section_job_roles(&self) -> &'static str;
    fn section_projects(&self) -> &'static str;

    // Tools section
    fn section_tools(&self) -> &'static str;

    // Project experience section header
    fn section_project_experience(&self) -> &'static str;

    // "Főbb jellemzőim" (My Main Characteristics) group
    fn section_main_chars(&self) -> &'static str;
    fn role_achievements_title(&self) -> &'static str;
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)];
    fn digital_skills_title(&self) -> &'static str;
    fn digital_skills_text(&self) -> &'static str;
    fn role_hobbies_title(&self) -> &'static str;
    fn role_hobbies_intro(&self) -> &'static str;
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)];

    // Display tab
    fn display_nothing_selected(&self) -> &'static str;

    // Translate an item key to localized text
    fn item_label(&self, key: &str) -> &'static str;

    // Hints for filter items
    fn item_hint(&self, key: &str) -> &'static str;

    // PDF
    fn btn_generate_pdf(&self) -> &'static str;

    // Role selector (Profile tab)
    fn role_section_label(&self) -> &'static str;
    fn role_label(&self, key: &str) -> &'static str;
    fn role_title(&self, key: &str) -> &'static str;
    fn role_target_title(&self) -> &'static str;
    fn role_target_text(&self, key: &str) -> &'static str;
    fn role_strengths_title(&self) -> &'static str;
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)];
    fn role_weaknesses_title(&self) -> &'static str;
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)];

    // PWA install hint
    fn pwa_hint(&self) -> &'static str;

    // PDF footer
    fn pdf_footer_title(&self) -> &'static str;

    // Export button label
    fn btn_export(&self) -> &'static str;

    // Filter page hint between additive and filtering sections
    fn filter_hint(&self) -> &'static str;

    // Weaknesses modal text
    fn weaknesses_modal_text(&self) -> &'static str;

    /// Export all translatable texts to a JSON file and trigger a browser download.
    fn export(&self, filename: &str) {
        use serde_json::{Map, Value, json};

        let mut root = Map::new();

        // Simple string fields
        let mut simple = Map::new();
        simple.insert("tab_profile".into(), json!(self.tab_profile()));
        simple.insert("tab_filter".into(), json!(self.tab_filter()));
        simple.insert("tab_display".into(), json!(self.tab_display()));
        simple.insert("profile_name".into(), json!(self.profile_name()));
        simple.insert("profile_subtitle".into(), json!(self.profile_subtitle()));
        simple.insert("profile_title".into(), json!(self.profile_title()));
        simple.insert("profile_location".into(), json!(self.profile_location()));
        simple.insert("profile_email".into(), json!(self.profile_email()));
        simple.insert("profile_phone_hu".into(), json!(self.profile_phone_hu()));
        simple.insert("profile_phone_at".into(), json!(self.profile_phone_at()));
        simple.insert("section_skills".into(), json!(self.section_skills()));
        simple.insert("section_countries".into(), json!(self.section_countries()));
        simple.insert("section_languages".into(), json!(self.section_languages()));
        simple.insert("section_companies".into(), json!(self.section_companies()));
        simple.insert("section_certificates".into(), json!(self.section_certificates()));
        simple.insert("filter_select_all".into(), json!(self.filter_select_all()));
        simple.insert("filter_clear_all".into(), json!(self.filter_clear_all()));
        simple.insert("section_job_roles".into(), json!(self.section_job_roles()));
        simple.insert("section_projects".into(), json!(self.section_projects()));
        simple.insert("section_tools".into(), json!(self.section_tools()));
        simple.insert("section_project_experience".into(), json!(self.section_project_experience()));
        simple.insert("section_main_chars".into(), json!(self.section_main_chars()));
        simple.insert("role_achievements_title".into(), json!(self.role_achievements_title()));
        simple.insert("digital_skills_title".into(), json!(self.digital_skills_title()));
        simple.insert("digital_skills_text".into(), json!(self.digital_skills_text()));
        simple.insert("role_hobbies_title".into(), json!(self.role_hobbies_title()));
        simple.insert("role_hobbies_intro".into(), json!(self.role_hobbies_intro()));
        simple.insert("display_nothing_selected".into(), json!(self.display_nothing_selected()));
        simple.insert("btn_generate_pdf".into(), json!(self.btn_generate_pdf()));
        simple.insert("btn_export".into(), json!(self.btn_export()));
        simple.insert("role_section_label".into(), json!(self.role_section_label()));
        simple.insert("role_target_title".into(), json!(self.role_target_title()));
        simple.insert("role_strengths_title".into(), json!(self.role_strengths_title()));
        simple.insert("pwa_hint".into(), json!(self.pwa_hint()));
        simple.insert("pdf_footer_title".into(), json!(self.pdf_footer_title()));
        root.insert("texts".into(), Value::Object(simple));

        // Achievements (title, description pairs)
        let achievements: Vec<Value> = self.role_achievements().iter()
            .map(|(t, d)| json!({"title": t, "description": d}))
            .collect();
        root.insert("role_achievements".into(), Value::Array(achievements));

        // Hobbies (title, description pairs)
        let hobbies: Vec<Value> = self.role_hobbies().iter()
            .map(|(t, d)| json!({"title": t, "description": d}))
            .collect();
        root.insert("role_hobbies".into(), Value::Array(hobbies));

        // Item labels and hints (keyed by item key)
        let all_item_keys: Vec<&str> = SKILL_KEYS.iter()
            .chain(COUNTRY_KEYS)
            .chain(LANGUAGE_KEYS)
            .chain(COMPANY_KEYS)
            .chain(CERTIFICATE_KEYS)
            .chain(JOB_ROLE_KEYS)
            .chain(PROJECT_KEYS)
            .chain(TOOL_KEYS)
            .chain(MAIN_CHARS_KEYS)
            .chain(WORKPLACE_KEYS)
            .chain(EXPERTISE_KEYS)
            .copied()
            .collect();

        let mut items = Map::new();
        for key in &all_item_keys {
            let label = self.item_label(key);
            let hint = self.item_hint(key);
            let mut entry = Map::new();
            entry.insert("label".into(), json!(label));
            if !hint.is_empty() {
                entry.insert("hint".into(), json!(hint));
            }
            items.insert((*key).into(), Value::Object(entry));
        }
        root.insert("items".into(), Value::Object(items));

        // Roles (keyed by role key)
        let mut roles = Map::new();
        for &rk in ROLE_KEYS {
            let mut role = Map::new();
            role.insert("label".into(), json!(self.role_label(rk)));
            role.insert("title".into(), json!(self.role_title(rk)));
            role.insert("target_text".into(), json!(self.role_target_text(rk)));
            let strengths: Vec<Value> = self.role_strengths(rk).iter()
                .map(|(t, d)| json!({"title": t, "description": d}))
                .collect();
            role.insert("strengths".into(), Value::Array(strengths));
            roles.insert(rk.into(), Value::Object(role));
        }
        root.insert("roles".into(), Value::Object(roles));

        // Serialize and trigger download
        let json_str = serde_json::to_string_pretty(&Value::Object(root))
            .unwrap_or_default();
        let escaped = json_str
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('\n', "\\n");

        let js = format!(
            r#"(function() {{
                var json = '{escaped}';
                var blob = new Blob([json], {{type: 'application/json'}});
                var url = URL.createObjectURL(blob);
                var a = document.createElement('a');
                a.href = url;
                a.download = '{filename}';
                document.body.appendChild(a);
                a.click();
                document.body.removeChild(a);
                URL.revokeObjectURL(url);
            }})()"#
        );
        dioxus::document::eval(&js);
    }
}

/// Factory function
pub fn ui_i18n(lang: Language) -> Box<dyn UiI18n> {
    match lang {
        Language::English => Box::new(EnglishUi),
        Language::German => Box::new(GermanUi),
        Language::Hungarian => Box::new(HungarianUi),
        Language::French => Box::new(FrenchUi),
        Language::Finnish => Box::new(FinnishUi),
        Language::Spanish => Box::new(SpanishUi),
        Language::Greek => Box::new(GreekUi),
        Language::Italian => Box::new(ItalianUi),
        Language::Japanese => Box::new(JapaneseUi),
        Language::Tibetan => Box::new(TibetanUi),
        Language::Burmese => Box::new(BurmeseUi),
        Language::Vietnamese => Box::new(VietnameseUi),
    }
}
