use dioxus::prelude::*;
use serde::{Serialize, Deserialize};
use crate::i18n::Language;
use super::tabs::Tab;

#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Role {
    #[default]
    SoftwareEngineer,
    ProjectOwner,
    TestManager,
    PrivateTutor,
    IdeaCreatorOrMuse,
    FamilyFather,
}

impl Role {
    pub fn key(&self) -> &'static str {
        match self {
            Role::SoftwareEngineer => "szm",
            Role::ProjectOwner => "po",
            Role::TestManager => "tm",
            Role::PrivateTutor => "mt",
            Role::IdeaCreatorOrMuse => "ic",
            Role::FamilyFather => "ca",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "po" => Role::ProjectOwner,
            "tm" => Role::TestManager,
            "mt" => Role::PrivateTutor,
            "ca" => Role::FamilyFather,
            "ic" => Role::IdeaCreatorOrMuse,
            _ => Role::SoftwareEngineer,
        }
    }
}

/// All checkbox item keys used across filters.
/// Each key is a &'static str that the i18n trait can translate.
pub const SKILL_KEYS: &[&str] = &[
    "c_embedded", "c_win_gui", "cpp_win_gui", "cpp_linux_server",
    "csharp", "sql", "rust", "cryptocurrencies", "multimedia",
    "system_design", "project_management", "test_management",
    "automated_testing", "manual_testing", "erp", "administration",
    "leading", "auto_test_dev",
];

pub const COUNTRY_KEYS: &[&str] = &[
    "hungary", "germany", "austria", "usa",
];

pub const LANGUAGE_KEYS: &[&str] = &[
    "lang_hungarian", "lang_german", "lang_english",
];

pub const COMPANY_KEYS: &[&str] = &[
    "mol", "bako", "teamcom", "vilati", "mediso",
    "bosch", "porsche", "sigmatek", "telekom", "freelancer", "bitnok", "vortexledger",
];

pub const CERTIFICATE_KEYS: &[&str] = &[
    "cert_dotnet", "cert_sql", "cert_canoe", "cert_daf",
    "cert_diploma", "cert_germanistik", "cert_istqb", "cert_js",
    "cert_moderation", "cert_access", "cert_pm", "cert_presentation",
    "cert_ai", "cert_scrum", "cert_driving",
];

// ── Sankey-based groups ──

pub const JOB_ROLE_KEYS: &[&str] = &[
    "jr_admin", "jr_sw_dev", "jr_dept_head", "jr_tester",
    "jr_test_mgr", "jr_test_dev", "jr_project_mgr", "jr_tutor",
    "jr_idea_creator", "jr_investor", "jr_trader", "jr_moderator",
];

pub const PROJECT_KEYS: &[&str] = &[
    "pj_labor", "pj_erp_system",
    "pj_db_finance", "pj_cwl_kwg", "pj_authors_dream", "pj_citibank",
    "pj_junction", "pj_btc5000", "pj_sk24", "pj_ocit", "pj_debrecen",
    "pj_medical",
    "pj_car_body", "pj_dcdc", "pj_erp_bosch", "pj_test_designer",
    "pj_test_net", "pj_truck_body", "pj_test_tools", "pj_window_lifter",
    "pj_contract", "pj_asanet", "pj_lynx", "pj_sms_email",
    "pj_customer_cards", "pj_e_billing", "pj_mein_auto",
    "pj_mobil_car", "pj_supplier_inv",
    "pj_prufloader", "pj_georoute",
    "pj_ref1", "pj_ref2",
    "pj_phase1_genesis", "pj_phase2_altcoins", "pj_phase3_iota",
    "pj_phase4_rwa", "pj_phase5_space", "pj_phase6_stellar",
];

// ── Tools (IDEs, testing tools, compilers, etc.) ──

pub const TOOL_KEYS: &[&str] = &[
    "tl_visual_studio", "tl_ms_office", "tl_clearcase", "tl_clearquest",
    "tl_doors", "tl_isystem", "tl_dspace", "tl_ni_teststand",
    "tl_ni_cvi", "tl_agilent", "tl_opentest", "tl_authors_dream",
    "tl_authorware", "tl_python", "tl_snow", "tl_keil",
    "tl_cosmic", "tl_gnu_cc", "tl_tornado", "tl_java_sdk",
    "tl_structured_text", "tl_node_js", "tl_digital_skills",
];

// ── "Főbb jellemzőim" (My Main Characteristics) group ──

pub const MAIN_CHARS_KEYS: &[&str] = &[
    "mc_strengths", "mc_weaknesses", "mc_achievements",
    "mc_countries", "mc_languages", "mc_certificates",
    "mc_digital_skills", "mc_hobbies",
];

// ── Project experience (extracted from CV pages 4+) ──

pub struct ProjectEntry {
    pub company_key: &'static str,
    pub date_interval: &'static str,
    pub project_key: &'static str,
    pub job_role_keys: &'static [&'static str],
    pub skill_keys: &'static [&'static str],
    pub tool_keys: &'static [&'static str],
}

pub const PROJECT_EXPERIENCE: &[ProjectEntry] = &[
    // ── Vortexledger ──
    // ProjectEntry { company_key: "vortexledger", date_interval: "2018–2026", project_key: "pj_phase5_space",
    //     job_role_keys: &["jr_project_mgr", "jr_idea_creator", "jr_investor", "jr_trader", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
    //     skill_keys: &["cryptocurrencies"], tool_keys: &["tl_digital_skills"] },
    // ProjectEntry { company_key: "vortexledger", date_interval: "2026–", project_key: "pj_phase6_stellar",
    //     job_role_keys: &["jr_project_mgr", "jr_idea_creator", "jr_investor", "jr_trader", "jr_moderator", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
    //     skill_keys: &["cryptocurrencies", "rust"], tool_keys: &["tl_digital_skills"] },

    // ── Bitnök ──
    ProjectEntry { company_key: "bitnok", date_interval: "2011–2013", project_key: "pj_phase1_genesis",
        job_role_keys: &["jr_idea_creator", "jr_investor", "jr_trader", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
        skill_keys: &["cryptocurrencies"], tool_keys: &["tl_digital_skills"] },
    ProjectEntry { company_key: "bitnok", date_interval: "2013–2015", project_key: "pj_phase2_altcoins",
        job_role_keys: &["jr_idea_creator", "jr_investor", "jr_trader", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
        skill_keys: &["cryptocurrencies"], tool_keys: &["tl_digital_skills"] },
    ProjectEntry { company_key: "bitnok", date_interval: "2015–2016", project_key: "pj_phase3_iota",
        job_role_keys: &["jr_idea_creator", "jr_investor", "jr_trader", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
        skill_keys: &["cryptocurrencies"], tool_keys: &["tl_digital_skills"] },
    ProjectEntry { company_key: "bitnok", date_interval: "2016–2018", project_key: "pj_phase4_rwa",
        job_role_keys: &["jr_project_mgr", "jr_idea_creator", "jr_investor", "jr_trader", "jr_sw_dev", "jr_tester", "jr_test_mgr", "jr_admin"],
        skill_keys: &["cryptocurrencies"], tool_keys: &["tl_digital_skills"] },

    // ── Deutsche Telekom ──
    ProjectEntry { company_key: "telekom", date_interval: "2022.03–2024.03", project_key: "pj_georoute",
        job_role_keys: &["jr_admin"], skill_keys: &["sql", "administration"], tool_keys: &["tl_snow"] },

    // ── Sigmatek ──
    ProjectEntry { company_key: "sigmatek", date_interval: "2016.02–2016.09", project_key: "pj_prufloader",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["csharp", "sql"], tool_keys: &["tl_visual_studio", "tl_structured_text"] },

    // ── Porsche Informatik ──
    ProjectEntry { company_key: "porsche", date_interval: "2010.11–2015.09", project_key: "pj_contract",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2010.11–2015.09", project_key: "pj_asanet",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2013.02–2015.09", project_key: "pj_lynx",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2010.11–2015.09", project_key: "pj_sms_email",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2014.04–2015.09", project_key: "pj_customer_cards",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2012.01–2015.09", project_key: "pj_e_billing",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2011.05–2015.09", project_key: "pj_mein_auto",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2012.07–2015.09", project_key: "pj_mobil_car",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_linux_server", "sql"], tool_keys: &[] },
    ProjectEntry { company_key: "porsche", date_interval: "2012.07–2014.10", project_key: "pj_supplier_inv",
        job_role_keys: &["jr_sw_dev", "jr_tester"], skill_keys: &["cpp_win_gui", "cpp_linux_server", "sql"], tool_keys: &[] },

    // ── Robert Bosch ──
    ProjectEntry { company_key: "bosch", date_interval: "2009.11–2010.09", project_key: "pj_car_body",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_embedded"],
        tool_keys: &["tl_cosmic", "tl_isystem", "tl_visual_studio", "tl_clearcase", "tl_clearquest", "tl_doors"] },
    ProjectEntry { company_key: "bosch", date_interval: "2009.09–2009.10", project_key: "pj_dcdc",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_embedded"],
        tool_keys: &["tl_visual_studio", "tl_clearcase"] },
    ProjectEntry { company_key: "bosch", date_interval: "2009.03–2009.08", project_key: "pj_erp_bosch",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["csharp", "sql", "erp"],
        tool_keys: &["tl_visual_studio", "tl_ms_office"] },
    ProjectEntry { company_key: "bosch", date_interval: "2008.03–2009.03", project_key: "pj_test_designer",
        job_role_keys: &["jr_test_mgr", "jr_sw_dev"], skill_keys: &["csharp", "test_management"],
        tool_keys: &["tl_visual_studio", "tl_python", "tl_dspace", "tl_ms_office"] },
    ProjectEntry { company_key: "bosch", date_interval: "2007.06–2008.03", project_key: "pj_test_tools",
        job_role_keys: &["jr_test_dev"], skill_keys: &["automated_testing"],
        tool_keys: &["tl_opentest", "tl_ms_office"] },
    ProjectEntry { company_key: "bosch", date_interval: "2005.10–2008.03", project_key: "pj_window_lifter",
        job_role_keys: &["jr_tester", "jr_test_dev", "jr_sw_dev"], skill_keys: &["csharp", "automated_testing", "manual_testing"],
        tool_keys: &["tl_ni_teststand", "tl_agilent", "tl_visual_studio", "tl_ms_office", "tl_opentest", "tl_ni_cvi"] },
    ProjectEntry { company_key: "bosch", date_interval: "2007.01–2008.03", project_key: "pj_test_net",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["csharp"],
        tool_keys: &["tl_visual_studio", "tl_ms_office"] },
    ProjectEntry { company_key: "bosch", date_interval: "2006.06–2007.06", project_key: "pj_truck_body",
        job_role_keys: &["jr_test_mgr"], skill_keys: &["test_management"],
        tool_keys: &["tl_ms_office"] },

    // ── Mediso ──
    ProjectEntry { company_key: "mediso", date_interval: "2005.08–2005.09", project_key: "pj_medical",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["cpp_win_gui", "c_win_gui"],
        tool_keys: &["tl_visual_studio"] },

    // ── Vilati ──
    ProjectEntry { company_key: "vilati", date_interval: "2003.06–2005.07", project_key: "pj_ocit",
        job_role_keys: &["jr_dept_head", "jr_sw_dev"], skill_keys: &["c_embedded", "system_design", "leading"],
        tool_keys: &["tl_gnu_cc"] },
    ProjectEntry { company_key: "vilati", date_interval: "2003.06–2003.11", project_key: "pj_debrecen",
        job_role_keys: &["jr_dept_head"], skill_keys: &["system_design", "leading"],
        tool_keys: &[] },
    ProjectEntry { company_key: "vilati", date_interval: "2002.09–2002.12", project_key: "pj_junction",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["cpp_win_gui", "c_win_gui"],
        tool_keys: &["tl_visual_studio", "tl_java_sdk"] },
    ProjectEntry { company_key: "vilati", date_interval: "2002.03–2003.05", project_key: "pj_btc5000",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_embedded"],
        tool_keys: &["tl_tornado", "tl_java_sdk"] },
    ProjectEntry { company_key: "vilati", date_interval: "2001.04–2002.02", project_key: "pj_sk24",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_embedded"],
        tool_keys: &["tl_keil"] },

    // ── Teamcom ──
    ProjectEntry { company_key: "teamcom", date_interval: "1998.06–2001.03", project_key: "pj_db_finance",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_win_gui", "multimedia"],
        tool_keys: &["tl_authors_dream", "tl_visual_studio"] },
    ProjectEntry { company_key: "teamcom", date_interval: "1997.01–1998.10", project_key: "pj_cwl_kwg",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_win_gui", "multimedia"],
        tool_keys: &["tl_authors_dream"] },
    ProjectEntry { company_key: "teamcom", date_interval: "1995.07–2001.03", project_key: "pj_authors_dream",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_win_gui", "multimedia"],
        tool_keys: &["tl_visual_studio"] },
    ProjectEntry { company_key: "teamcom", date_interval: "1995.02–1995.06", project_key: "pj_citibank",
        job_role_keys: &["jr_sw_dev"], skill_keys: &["c_win_gui"],
        tool_keys: &["tl_authorware", "tl_visual_studio"] },

    // ── MOL ──
    ProjectEntry { company_key: "mol", date_interval: "1993.03–1994.10", project_key: "pj_labor",
        job_role_keys: &["jr_admin"], skill_keys: &["administration"],
        tool_keys: &[] },

    // ── Bäko-Hungaria ──
    ProjectEntry { company_key: "bako", date_interval: "1993.03–1994.10", project_key: "pj_erp_system",
        job_role_keys: &["jr_admin"], skill_keys: &["administration", "erp"],
        tool_keys: &[] },

    // ── Szabadúszó / Freelancer ──
    ProjectEntry { company_key: "freelancer", date_interval: "2024.05–2024.06", project_key: "pj_ref1",
        job_role_keys: &["jr_tutor"], skill_keys: &["cryptocurrencies"],
        tool_keys: &[] },
    ProjectEntry { company_key: "freelancer", date_interval: "2024.06–2025.01.20", project_key: "pj_ref2",
        job_role_keys: &["jr_tutor"], skill_keys: &["cryptocurrencies"],
        tool_keys: &[] },
];

/// Given selected companies, return the set of project/job-role/skill/tool keys
/// that are reachable from those companies via PROJECT_EXPERIENCE.
/// When no companies are selected, everything is available (no restriction).
pub struct AvailableKeys {
    pub projects: Vec<&'static str>,
    pub job_roles: Vec<&'static str>,
    pub skills: Vec<&'static str>,
    pub tools: Vec<&'static str>,
}

pub fn available_keys_for_companies(selected_companies: &[&str]) -> AvailableKeys {
    if selected_companies.is_empty() {
        return AvailableKeys {
            projects: PROJECT_KEYS.to_vec(),
            job_roles: JOB_ROLE_KEYS.to_vec(),
            skills: SKILL_KEYS.to_vec(),
            tools: TOOL_KEYS.to_vec(),
        };
    }

    let mut projects = Vec::new();
    let mut job_roles = Vec::new();
    let mut skills = Vec::new();
    let mut tools = Vec::new();

    for entry in PROJECT_EXPERIENCE {
        if !selected_companies.contains(&entry.company_key) {
            continue;
        }
        if !projects.contains(&entry.project_key) {
            projects.push(entry.project_key);
        }
        for &jr in entry.job_role_keys {
            if !job_roles.contains(&jr) { job_roles.push(jr); }
        }
        for &sk in entry.skill_keys {
            if !skills.contains(&sk) { skills.push(sk); }
        }
        for &tl in entry.tool_keys {
            if !tools.contains(&tl) { tools.push(tl); }
        }
    }

    AvailableKeys { projects, job_roles, skills, tools }
}

const STORAGE_KEY: &str = "profil_app_state";

/// Serializable snapshot of the entire app state for localStorage.
#[derive(Clone, Serialize, Deserialize)]
struct PersistedState {
    language: Language,
    active_tab: Tab,
    #[serde(default)]
    selected_role: Role,
    selected_skills: Vec<String>,
    selected_companies: Vec<String>,
    #[serde(default)]
    selected_job_roles: Vec<String>,
    #[serde(default)]
    selected_projects: Vec<String>,
    #[serde(default)]
    selected_main_chars: Vec<String>,
    #[serde(default)]
    selected_tools: Vec<String>,
}

/// Convert a `Vec<String>` back to `Vec<&'static str>` by matching against
/// the known key slices.  Unknown values are silently dropped.
fn resolve_keys(saved: &[String], known: &[&'static str]) -> Vec<&'static str> {
    saved
        .iter()
        .filter_map(|s| known.iter().find(|&&k| k == s.as_str()).copied())
        .collect()
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

// ── URL hash state ──

fn get_hash() -> Option<String> {
    let window = web_sys::window()?;
    let href = window.location().href().ok()?;
    let hash_pos = href.find('#')?;
    let fragment = &href[hash_pos + 1..];
    if fragment.is_empty() { None } else { Some(fragment.to_string()) }
}

fn parse_hash(hash: &str) -> std::collections::HashMap<String, String> {
    hash.split('&')
        .filter_map(|pair| {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next()?.to_string();
            let val = parts.next().unwrap_or("").to_string();
            Some((key, val))
        })
        .collect()
}

fn load_from_hash() -> Option<PersistedState> {
    let hash = get_hash();
    web_sys::console::log_1(&format!("[profil] get_hash => {:?}", hash).into());
    let hash = hash?;
    let params = parse_hash(&hash);
    web_sys::console::log_1(&format!("[profil] hash params => {:?}", params).into());
    // require at least 'lang' to treat it as a valid state hash
    let lang = Language::from_english_name(params.get("lang")?)?;
    web_sys::console::log_1(&format!("[profil] load_from_hash => lang={:?}", lang.english_name()).into());
    let tab = params.get("tab")
        .and_then(|t| Tab::from_name(t))
        .unwrap_or_default();
    let role = params.get("role")
        .map(|r| Role::from_key(r))
        .unwrap_or_default();
    Some(PersistedState {
        language: lang,
        active_tab: tab,
        selected_role: role,
        selected_skills: params.get("skills").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
        selected_companies: params.get("companies").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
        selected_job_roles: params.get("jobroles").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
        selected_projects: params.get("projects").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
        selected_main_chars: params.get("chars").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
        selected_tools: params.get("tools").map(|s| s.split(',').map(String::from).collect()).unwrap_or_default(),
    })
}

/// Build the URL hash fragment (without the leading `#`) representing the current app state.
pub fn build_state_hash(s: &AppState) -> String {
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("lang={}", s.language.read().english_name()));
    parts.push(format!("tab={}", s.active_tab.read().name()));
    parts.push(format!("role={}", s.selected_role.read().key()));
    let skills: Vec<&str> = s.selected_skills.read().clone();
    if !skills.is_empty() {
        parts.push(format!("skills={}", skills.join(",")));
    }
    let companies: Vec<&str> = s.selected_companies.read().clone();
    if !companies.is_empty() {
        parts.push(format!("companies={}", companies.join(",")));
    }
    let job_roles: Vec<&str> = s.selected_job_roles.read().clone();
    if !job_roles.is_empty() {
        parts.push(format!("jobroles={}", job_roles.join(",")));
    }
    let projects: Vec<&str> = s.selected_projects.read().clone();
    if !projects.is_empty() {
        parts.push(format!("projects={}", projects.join(",")));
    }
    let chars: Vec<&str> = s.selected_main_chars.read().clone();
    if !chars.is_empty() {
        parts.push(format!("chars={}", chars.join(",")));
    }
    let tools: Vec<&str> = s.selected_tools.read().clone();
    if !tools.is_empty() {
        parts.push(format!("tools={}", tools.join(",")));
    }
    parts.join("&")
}

fn save_to_hash(state: &PersistedState) {
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("lang={}", state.language.english_name()));
    parts.push(format!("tab={}", state.active_tab.name()));
    parts.push(format!("role={}", state.selected_role.key()));
    if !state.selected_skills.is_empty() {
        parts.push(format!("skills={}", state.selected_skills.join(",")));
    }
    if !state.selected_companies.is_empty() {
        parts.push(format!("companies={}", state.selected_companies.join(",")));
    }
    if !state.selected_job_roles.is_empty() {
        parts.push(format!("jobroles={}", state.selected_job_roles.join(",")));
    }
    if !state.selected_projects.is_empty() {
        parts.push(format!("projects={}", state.selected_projects.join(",")));
    }
    if !state.selected_main_chars.is_empty() {
        parts.push(format!("chars={}", state.selected_main_chars.join(",")));
    }
    if !state.selected_tools.is_empty() {
        parts.push(format!("tools={}", state.selected_tools.join(",")));
    }
    let hash = parts.join("&");
    if let Some(window) = web_sys::window() {
        let _ = window.location().set_hash(&hash);
    }
}

fn load_persisted() -> Option<PersistedState> {
    let storage = local_storage()?;
    let json = storage.get_item(STORAGE_KEY).ok()??;
    serde_json::from_str(&json).ok()
}

fn save_persisted(state: &PersistedState) {
    if let Some(storage) = local_storage() {
        if let Ok(json) = serde_json::to_string(state) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub language: Signal<Language>,
    pub active_tab: Signal<Tab>,
    pub selected_role: Signal<Role>,
    pub selected_skills: Signal<Vec<&'static str>>,
    pub selected_companies: Signal<Vec<&'static str>>,
    pub selected_job_roles: Signal<Vec<&'static str>>,
    pub selected_projects: Signal<Vec<&'static str>>,
    pub selected_main_chars: Signal<Vec<&'static str>>,
    pub selected_tools: Signal<Vec<&'static str>>,
    pub show_weaknesses_modal: Signal<bool>,
}

pub fn use_app_state() -> AppState {
    // URL hash takes priority, then localStorage, then defaults.
    let persisted = load_from_hash().or_else(load_persisted);
    let is_first_start = persisted.is_none();

    // Pre-extract all values to avoid borrow-after-move in closures.
    let p_lang = persisted.as_ref().map(|p| p.language).unwrap_or_default();
    let p_tab = persisted.as_ref().map(|p| p.active_tab).unwrap_or_default();
    let p_role = persisted.as_ref().map(|p| p.selected_role).unwrap_or(Role::SoftwareEngineer);
    let p_skills = persisted.as_ref()
        .map(|p| resolve_keys(&p.selected_skills, SKILL_KEYS))
        .unwrap_or_default();
    let p_companies = if is_first_start {
        vec!["vilati", "porsche"]
    } else {
        persisted.as_ref()
            .map(|p| resolve_keys(&p.selected_companies, COMPANY_KEYS))
            .unwrap_or_default()
    };
    let p_job_roles = persisted.as_ref()
        .map(|p| resolve_keys(&p.selected_job_roles, JOB_ROLE_KEYS))
        .unwrap_or_default();
    let p_projects = persisted.as_ref()
        .map(|p| resolve_keys(&p.selected_projects, PROJECT_KEYS))
        .unwrap_or_default();
    let p_main_chars = if is_first_start {
        vec!["mc_strengths", "mc_languages"]
    } else {
        persisted.as_ref()
            .map(|p| resolve_keys(&p.selected_main_chars, MAIN_CHARS_KEYS))
            .unwrap_or_default()
    };
    let p_tools = persisted.as_ref()
        .map(|p| resolve_keys(&p.selected_tools, TOOL_KEYS))
        .unwrap_or_default();

    let state = AppState {
        language: use_signal(move || p_lang),
        active_tab: use_signal(move || p_tab),
        selected_role: use_signal(move || p_role),
        selected_skills: use_signal(move || p_skills.clone()),
        selected_companies: use_signal(move || p_companies.clone()),
        selected_job_roles: use_signal(move || p_job_roles.clone()),
        selected_projects: use_signal(move || p_projects.clone()),
        selected_main_chars: use_signal(move || p_main_chars.clone()),
        selected_tools: use_signal(move || p_tools.clone()),
        show_weaknesses_modal: use_signal(|| false),
    };

    state
}

/// Call this inside a `use_effect` to auto-save whenever any signal changes.
pub fn persist(s: &AppState) {
    let snapshot = PersistedState {
        language: *s.language.read(),
        active_tab: *s.active_tab.read(),
        selected_role: *s.selected_role.read(),
        selected_skills: s.selected_skills.read().iter().map(|s| s.to_string()).collect(),
        selected_companies: s.selected_companies.read().iter().map(|s| s.to_string()).collect(),
        selected_job_roles: s.selected_job_roles.read().iter().map(|s| s.to_string()).collect(),
        selected_projects: s.selected_projects.read().iter().map(|s| s.to_string()).collect(),
        selected_main_chars: s.selected_main_chars.read().iter().map(|s| s.to_string()).collect(),
        selected_tools: s.selected_tools.read().iter().map(|s| s.to_string()).collect(),
    };
    save_persisted(&snapshot);
    save_to_hash(&snapshot);
}
