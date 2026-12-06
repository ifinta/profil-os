use dioxus::prelude::*;
use crate::i18n::Language;
use crate::ui::state::{AppState, Role};
use crate::ui::i18n::UiI18n;

#[component]
fn LanguageSelect(
    current_lang: Language,
    on_change: EventHandler<Language>,
) -> Element {
    let mut is_open = use_signal(|| false);

    let languages = [
        (Language::English, "English", ""),
        (Language::Hungarian, "Magyar", ""),
        (Language::German, "Deutsch", ""),
        (Language::French, "Français", ""),
        (Language::Finnish, "Suomi", ""),
        (Language::Spanish, "Español", ""),
        (Language::Greek, "Ελληνικά", ""),
        (Language::Italian, "Italiano", ""),
        (Language::Japanese, "日本語", "always-japanese"),
        (Language::Tibetan, "བོད་སྐད།", "always-tibetan"),
        (Language::Burmese, "ဗမာစာ", "always-burmese"),
        (Language::Vietnamese, "Tiếng Việt", "always-vietnamese"),
    ];

    let current_label = languages.iter()
        .find(|(l, _, _)| *l == current_lang)
        .map(|(_, name, _)| *name)
        .unwrap_or("Select Language");

    let tibetan_class = match current_lang {
        Language::Tibetan => "tibetan-container",
        Language::Japanese => "japanese-container",
        Language::Burmese => "burmese-container",
        Language::Vietnamese => "vietnamese-container",
        _ => "",
    };

    rsx! {
        div { class: "custom-select-wrapper {tibetan_class}",
            div {
                class: "custom-select-trigger",
                style: "border-color: #667eea;",
                onclick: move |_| is_open.toggle(),
                "{current_label}"
                span { style: "margin-left: 10px; font-size: 0.8em; color: #667eea;", if *is_open.read() { "▲" } else { "▼" } }
            }
            if *is_open.read() {
                div {
                    class: "click-away-overlay",
                    onclick: move |_| is_open.set(false),
                }
            }
            if *is_open.read() {
                ul { class: "custom-options-list",
                    style: "max-height: 300px; overflow-y: auto;",
                    for (lang_variant, name, extra_class) in languages {
                        li {
                            class: "custom-option {extra_class}",
                            onclick: move |_| {
                                on_change.call(lang_variant);
                                is_open.set(false);
                            },
                            "{name}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RoleSelect(
    current_role: Role,
    roles: Vec<(&'static str, String)>,
    on_change: EventHandler<Role>,
    tibetan_class: String,
) -> Element {
    let mut is_open = use_signal(|| false);

    let current_label = roles.iter()
        .find(|(key, _)| Role::from_key(key) == current_role)
        .map(|(_, label)| label.clone())
        .unwrap_or_else(|| "Select Role".to_string());

    rsx! {
        div { class: "custom-select-wrapper {tibetan_class}",
            div {
                class: "custom-select-trigger",
                style: "border-color: #764ba2;",
                onclick: move |_| is_open.toggle(),
                "{current_label}"
                span { style: "margin-left: 10px; font-size: 0.8em; color: #764ba2;", if *is_open.read() { "▲" } else { "▼" } }
            }
            if *is_open.read() {
                div {
                    class: "click-away-overlay",
                    onclick: move |_| is_open.set(false),
                }
            }
            if *is_open.read() {
                ul { class: "custom-options-list",
                    for (key, label) in roles.iter() {
                        {
                            let role = Role::from_key(key);
                            let label = label.clone();
                            rsx! {
                                li {
                                    class: "custom-option",
                                    onclick: move |_| {
                                        on_change.call(role);
                                        is_open.set(false);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_profile_tab(mut s: AppState, i18n: &dyn UiI18n) -> Element {
    let lang = *s.language.read();
    let tibetan_class = match lang {
        Language::Tibetan => "tibetan-container",
        Language::Japanese => "japanese-container",
        Language::Burmese => "burmese-container",
        Language::Vietnamese => "vietnamese-container",
        _ => "",
    };
    let role = *s.selected_role.read();
    let role_key = role.key();

    let roles = vec![
        ("szm", i18n.role_label("szm").to_string()),
        ("po", i18n.role_label("po").to_string()),
        ("tm", i18n.role_label("tm").to_string()),
        ("mt", i18n.role_label("mt").to_string()),
        ("ca", i18n.role_label("ca").to_string()),
        ("ic", i18n.role_label("ic").to_string()),
    ];

    rsx! {
        // Language selector
        div { style: "margin-bottom: 16px;",
            LanguageSelect {
                current_lang: lang,
                on_change: move |new_lang: Language| {
                    let mut language = s.language;
                    language.set(new_lang);
                },
            }
        }

        div { style: "text-align: center;",
            // Profile photo (round)
            img {
                src: "photo.png",
                alt: "Istvan Finta",
                style: "width: 120px; height: 120px; border-radius: 50%; object-fit: cover; margin: 0 auto 16px; display: block; box-shadow: 0 4px 15px rgba(102,126,234,0.4); border: 3px solid #667eea;",
            }
        }

        // Role selector
        div { style: "margin-bottom: 16px;",
            RoleSelect {
                current_role: role,
                roles: roles,
                tibetan_class: tibetan_class.to_string(),
                on_change: move |new_role: Role| {
                    let mut selected_role = s.selected_role;
                    selected_role.set(new_role);

                    // Clear all checkbox selections
                    s.selected_skills.set(Vec::new());
                    s.selected_companies.set(Vec::new());
                    s.selected_job_roles.set(Vec::new());
                    s.selected_projects.set(Vec::new());
                    s.selected_main_chars.set(Vec::new());
                    s.selected_tools.set(Vec::new());

                    // Auto-select company based on role
                    match new_role {
                        Role::SoftwareEngineer => s.selected_companies.set(vec!["vilati", "porsche"]),
                        Role::ProjectOwner => s.selected_companies.set(vec!["vortexledger", "bitnok"]),
                        Role::TestManager => s.selected_companies.set(vec!["bosch"]),
                        Role::PrivateTutor => s.selected_companies.set(vec!["freelancer"]),
                        Role::IdeaCreatorOrMuse => s.selected_companies.set(vec!["bitnok"]),
                        Role::FamilyFather => {},
                    };

                    // Auto-select tools for Product Owner
                    if new_role == Role::ProjectOwner {
                        s.selected_tools.set(vec!["tl_digital_skills"]);
                    }

                    // Auto-select main characteristics: strengths + languages
                    match new_role {
                        Role::FamilyFather => s.selected_main_chars.set(vec!["mc_hobbies"]),
                        _ => s.selected_main_chars.set(vec!["mc_strengths", "mc_languages"]),
                    };
                },
            }
        }

        div { style: "text-align: center;",
            p { style: "margin: 0 0 20px; color: #888; font-size: 0.9em;",
                "{i18n.profile_location()}"
            }
        }

        // Contact info
        div { style: "background: #f8f9fa; padding: 16px; border-radius: 10px; margin-bottom: 20px; border: 1px solid #e9ecef;",
            div { style: "display: flex; align-items: center; gap: 10px; margin-bottom: 10px;",
                span { style: "font-size: 1.2em;", "\u{2709}" }
                a { style: "color: #667eea; text-decoration: none; font-size: 0.95em;",
                    href: "mailto:{i18n.profile_email()}",
                    "{i18n.profile_email()}"
                }
            }
            div { style: "display: flex; align-items: center; gap: 10px;",
                span { style: "font-size: 1.2em;", "\u{260E}" }
                span { style: "color: #555; font-size: 0.95em;",
                    "{i18n.profile_phone_hu()}"
                }
            }
            div { style: "display: flex; align-items: center; gap: 10px;",
                span { style: "font-size: 1.2em;", "\u{260E}" }
                span { style: "color: #555; font-size: 0.95em;",
                    "{i18n.profile_phone_at()}"
                }
            }
        }

        // Target section
        div { style: "text-align: left; padding: 16px; background: white; border-radius: 10px; border: 1px solid #e9ecef; margin-bottom: 16px;",
            h3 { style: "margin: 0 0 10px; color: #333; font-size: 1.1em;",
                "{i18n.role_target_title()}"
            }
            p { style: "margin: 0; color: #555; font-size: 0.9em; line-height: 1.6;",
                "{i18n.role_target_text(role_key)}"
            }
        }

    }
}
