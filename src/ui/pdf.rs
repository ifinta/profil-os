use dioxus::prelude::*;
use crate::i18n::Language;
use crate::ui::state::{AppState, COUNTRY_KEYS, LANGUAGE_KEYS, CERTIFICATE_KEYS, COMPANY_KEYS, PROJECT_EXPERIENCE};
use crate::ui::i18n::UiI18n;
use qrcode::QrCode;
use qrcode::render::svg;

/// Generate an inline SVG string for a QR code encoding the given URL.
pub fn build_qr_svg(url: &str) -> String {
    let qr = QrCode::new(url.as_bytes()).unwrap();
    qr.render::<svg::Color>()
        .min_dimensions(250, 250)
        .max_dimensions(250, 250)
        .quiet_zone(true)
        .build()
}

/// Build a styled HTML document and open the browser's Print dialog
/// so the user can save it as PDF (no external libraries needed).
pub fn generate_pdf(s: &AppState, i18n: &dyn UiI18n, lang: Language) {
    let body = build_pdf_html(s, i18n);
    let escaped = escape_for_js(&body);
    let is_tibetan = lang == Language::Tibetan;

    let js = format!(
        r#"(function() {{
            var isTibetan = {is_tibetan};
            var escaped = "{escaped}";

            function writePdf(fontFace, fontFamily) {{
                var w = window.open('', '_blank');
                if (!w) {{ alert('Please allow pop-ups to generate PDF.'); return; }}
                var html = '<!DOCTYPE html><html><head>' +
                    '<meta charset="UTF-8">' +
                    '<title>Profile</title>' +
                    '<style>' +
                    '@media print {{' +
                    '  body {{ margin: 0; padding: 12mm 14mm; }}' +
                    '  .no-print {{ display: none !important; }}' +
                    '}}' +
                    fontFace +
                    'body {{ ' + fontFamily + ' margin: 0; padding: 20px 30px; color: #333; }}' +
                    '</style></head><body>' +
                    escaped +
                    '<div class="no-print" style="text-align:center; margin-top:20px; display:flex; gap:12px; justify-content:center;">' +
                    '<button onclick="window.print()" style="padding:10px 30px; font-size:1em; font-weight:600; color:#fff; background:linear-gradient(135deg,#667eea,#764ba2); border:none; border-radius:8px; cursor:pointer;">\u{{1F5A8}} Print / Save PDF</button>' +
                    '<button onclick="window.close()" style="padding:10px 30px; font-size:1em; font-weight:600; color:#667eea; background:#fff; border:2px solid #667eea; border-radius:8px; cursor:pointer;">\u{{2715}} Cancel</button>' +
                    '</div></body></html>';
                w.document.write(html);
                w.document.close();
                if (isTibetan) {{
                    w.document.fonts.ready.then(function() {{
                        w.document.body.style.opacity = '1';
                    }});
                    w.document.body.style.opacity = '0';
                }}
            }}

            if (isTibetan) {{
                var baseUrl = window.location.href.substring(0, window.location.href.lastIndexOf('/') + 1);
                fetch(baseUrl + 'Jomolhari-Regular.ttf')
                    .then(function(r) {{ return r.blob(); }})
                    .then(function(blob) {{
                        var reader = new FileReader();
                        reader.onloadend = function() {{
                            var dataUrl = reader.result;
                            var fontFace = "@font-face {{ font-family: 'Jomolhari'; src: url('" + dataUrl + "') format('truetype'); }}";
                            writePdf(fontFace, "font-family: 'Jomolhari', serif;");
                        }};
                        reader.readAsDataURL(blob);
                    }});
            }} else {{
                writePdf('', 'font-family: sans-serif;');
            }}
        }})()"#
    );

    document::eval(&js);
}

pub fn escape_for_js(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn build_pdf_html(s: &AppState, i18n: &dyn UiI18n) -> String {
    let mut html = String::with_capacity(4096);

    // ── Profile section ──
    html.push_str("<div style=\"padding: 10px 20px;\">");

    // Name + subtitle + title header
    html.push_str(&format!(
        "<h1 style=\"margin: 0 0 2px; color: #333; font-size: 25px;\">{}</h1>",
        esc(i18n.profile_name())
    ));
    html.push_str(&format!(
        "<p style=\"margin: 0 0 2px; color: #555; font-size: 18px; font-style: italic;\">{}</p>",
        esc(i18n.profile_subtitle())
    ));
    let role_title = i18n.role_title(s.selected_role.read().key());
    html.push_str(&format!(
        "<p style=\"margin: 0 0 2px; color: #667eea; font-size: 20px; font-weight: 600;\">{}</p>",
        esc(role_title)
    ));
    html.push_str(&format!(
        "<p style=\"margin: 0 0 10px; color: #888; font-size: 18px;\">{}</p>",
        esc(i18n.profile_location())
    ));

    // Contact
    html.push_str(&format!(
        "<p style=\"margin: 0 0 4px; font-size: 18px; color: #555;\">✉ {} &nbsp; ☎ {} &nbsp; ☎ {}</p>",
        esc(i18n.profile_email()),
        esc(i18n.profile_phone_hu()),
        esc(i18n.profile_phone_at())
    ));

    // Target
    {
        let role_key = s.selected_role.read().key();
        let target_text = i18n.role_target_text(role_key);
        if !target_text.is_empty() {
            html.push_str(&format!(
                "<h3 style=\"margin: 14px 0 4px; color: #333; font-size: 20px;\">{}</h3>",
                esc(i18n.role_target_title())
            ));
            html.push_str(&format!(
                "<p style=\"margin: 0 0 14px; color: #555; font-size: 15px; line-height: 1.5;\">{}</p>",
                esc(target_text)
            ));
        }
    }

    // ── Filter choices (small text) ──
    html.push_str("<hr style=\"border: none; border-top: 1px solid #ddd; margin: 10px 0;\">");

    // ── Begin 3-column layout ──
    html.push_str("<div class=\"col-content\">");

    // ── "Főbb jellemzőim" items ──
    let mc = s.selected_main_chars.read();
    let role_key = s.selected_role.read().key();

    if mc.contains(&"mc_strengths") {
        html.push_str("<div style=\"margin-bottom: 10px; border-left: 3px solid #764ba2; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">");
        html.push_str(&format!(
            "<h4 style=\"margin: 0 0 4px; color: #764ba2; font-size: 15px;\">{}</h4>",
            esc(i18n.role_strengths_title())
        ));
        for (title, desc) in i18n.role_strengths(role_key) {
            html.push_str(&format!(
                "<div style=\"padding: 2px 0; border-bottom: 1px solid #eee;\"><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span> <span style=\"font-size: 11px; color: #888;\">— {}</span></div>",
                esc(title), esc(desc)
            ));
        }
        html.push_str("</div>");
    }

    if mc.contains(&"mc_weaknesses") {
        html.push_str("<div style=\"margin-bottom: 10px; border-left: 3px solid #dc3545; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">");
        html.push_str(&format!(
            "<h4 style=\"margin: 0 0 4px; color: #dc3545; font-size: 15px;\">{}</h4>",
            esc(i18n.role_weaknesses_title())
        ));
        for (title, desc) in i18n.role_weaknesses(role_key) {
            html.push_str(&format!(
                "<div style=\"padding: 2px 0; border-bottom: 1px solid #eee;\"><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span> <span style=\"font-size: 11px; color: #888;\">— {}</span></div>",
                esc(title), esc(desc)
            ));
        }
        html.push_str("</div>");
    }

    if mc.contains(&"mc_achievements") {
        html.push_str("<div style=\"margin-bottom: 10px; border-left: 3px solid #e83e8c; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">");
        html.push_str(&format!(
            "<h4 style=\"margin: 0 0 4px; color: #e83e8c; font-size: 15px;\">{}</h4>",
            esc(i18n.role_achievements_title())
        ));
        for (title, desc) in i18n.role_achievements() {
            html.push_str(&format!(
                "<div style=\"padding: 2px 0; border-bottom: 1px solid #eee;\"><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span> <span style=\"font-size: 11px; color: #888;\">— {}</span></div>",
                esc(title), esc(desc)
            ));
        }
        html.push_str("</div>");
    }

    // Countries, Languages, Certificates via mc_* toggles
    if mc.contains(&"mc_countries") {
        build_keyed_section(&mut html, i18n, i18n.section_countries(), COUNTRY_KEYS, "#28a745");
    }
    if mc.contains(&"mc_languages") {
        build_keyed_section(&mut html, i18n, i18n.section_languages(), LANGUAGE_KEYS, "#fd7e14");
    }
    if mc.contains(&"mc_certificates") {
        let mut sorted_certs = CERTIFICATE_KEYS.to_vec();
        sorted_certs.sort_by_key(|k| i18n.item_label(k));
        build_keyed_section(&mut html, i18n, i18n.section_certificates(), &sorted_certs, "#6f42c1");
    }
    if mc.contains(&"mc_digital_skills") {
        html.push_str("<div style=\"margin-bottom: 10px; border-left: 3px solid #17a2b8; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">");
        html.push_str(&format!(
            "<h4 style=\"margin: 0 0 4px; color: #17a2b8; font-size: 15px;\">{}</h4>",
            esc(i18n.digital_skills_title())
        ));
        for line in i18n.digital_skills_text().split('\n') {
            if line.is_empty() {
                html.push_str("<br>");
            } else {
                html.push_str(&format!(
                    "<p style=\"margin: 0 0 2px; font-size: 11px; color: #555; line-height: 1.3;\">{}</p>",
                    esc(line)
                ));
            }
        }
        html.push_str("</div>");
    }

    if mc.contains(&"mc_hobbies") {
        html.push_str("<div style=\"margin-bottom: 10px; border-left: 3px solid #20c997; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">");
        html.push_str(&format!(
            "<h4 style=\"margin: 0 0 4px; color: #20c997; font-size: 15px;\">{}</h4>",
            esc(i18n.role_hobbies_title())
        ));
        let intro = i18n.role_hobbies_intro();
        if !intro.is_empty() {
            html.push_str(&format!(
                "<p style=\"margin: 0 0 4px; font-size: 11px; color: #666; font-style: italic; line-height: 1.3;\">{}</p>",
                esc(intro)
            ));
        }
        for (title, desc) in i18n.role_hobbies() {
            html.push_str(&format!(
                "<div style=\"padding: 2px 0; border-bottom: 1px solid #eee;\"><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span>",
                esc(title)
            ));
            if !desc.is_empty() {
                html.push_str(&format!(
                    " <span style=\"font-size: 11px; color: #888;\">— {}</span>",
                    esc(desc)
                ));
            }
            html.push_str("</div>");
        }
        html.push_str("</div>");
    }

    // ── Project Experience ──
    let sk = s.selected_skills.read();
    let cm = s.selected_companies.read();
    let tl = s.selected_tools.read();
    let jr = s.selected_job_roles.read();
    let pj = s.selected_projects.read();

    let has_content_filter = !jr.is_empty() || !pj.is_empty() || !sk.is_empty() || !tl.is_empty();
    let show_project_experience = has_content_filter || !cm.is_empty();

    if show_project_experience {
        build_project_experience_section(&mut html, i18n, &cm, &jr, &pj, &sk, &tl);
    }

    // ── End 3-column layout ──
    html.push_str("</div>");

    // ── Footer: app credit + QR code + link ──
    let base_url = "https://ifinta.github.io/profil";
    let state_hash = super::state::build_state_hash(s);
    let app_url = format!("{}#{}", base_url, state_hash);
    let qr_svg = crate::ui::pdf::build_qr_svg(&app_url);
    html.push_str("<hr style=\"border: none; border-top: 1px solid #ddd; margin: 18px 0 10px;\">");
    html.push_str("<div style=\"text-align: center; padding: 8px 0;\">");
    html.push_str(&format!(
        "<p style=\"margin: 0 0 8px; font-size: 14px; color: #555;\">{}</p>",
        esc(i18n.pdf_footer_title())
    ));
    html.push_str(&format!(
        "<div style=\"width: 250px; height: 250px; margin: 0 auto 6px;\">{}</div>",
        qr_svg
    ));
    html.push_str(&format!(
        "<p style=\"margin: 0 0 4px; font-size: 14px;\"><a href=\"{}\" style=\"color: #667eea; text-decoration: none;\">{}</a></p>",
        esc(base_url), esc(base_url)
    ));
    html.push_str("<p style=\"margin: 0; font-size: 12px; color: #888;\">made in Europe (Hungary)</p>");
    html.push_str("</div>");

    html.push_str("</div>");
    html
}

/// Minimal HTML escaping for text content.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Build a keyed section (all items from a static key list) for the PDF.
fn build_keyed_section(html: &mut String, i18n: &dyn UiI18n, title: &str, keys: &[&str], color: &str) {
    html.push_str(&format!(
        "<div style=\"margin-bottom: 10px; border-left: 3px solid {}; padding: 6px 10px; background: #fafbfc; border-radius: 0 6px 6px 0;\">",
        color
    ));
    html.push_str(&format!(
        "<h4 style=\"margin: 0 0 4px; color: {}; font-size: 15px;\">{}</h4>",
        color,
        esc(title)
    ));
    for key in keys {
        let label = esc(i18n.item_label(key));
        let hint = i18n.item_hint(key);
        html.push_str(&format!(
            "<div style=\"padding: 2px 0; border-bottom: 1px solid #eee;\"><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span>",
            label
        ));
        if !hint.is_empty() {
            html.push_str(&format!(
                " <span style=\"font-size: 11px; color: #888;\">— {}</span>",
                esc(hint)
            ));
        }
        html.push_str("</div>");
    }
    html.push_str("</div>");
}

/// Build the project experience section for the PDF, grouped by company.
fn build_project_experience_section(
    html: &mut String,
    i18n: &dyn UiI18n,
    companies: &[&str],
    job_roles: &[&str],
    projects: &[&str],
    skills: &[&str],
    tools: &[&str],
) {
    let has_content_filter = !job_roles.is_empty()
        || !projects.is_empty()
        || !skills.is_empty()
        || !tools.is_empty();

    // If companies selected, restrict to those; otherwise consider all companies.
    // Reversed order (newest first).
    let company_order: Vec<&str> = if companies.is_empty() {
        let mut v = COMPANY_KEYS.to_vec();
        v.reverse();
        v
    } else {
        let mut v: Vec<&str> = COMPANY_KEYS
            .iter()
            .filter(|c| companies.contains(c))
            .copied()
            .collect();
        v.reverse();
        v
    };

    let mut has_any = false;

    for &company_key in &company_order {
        let entries: Vec<_> = PROJECT_EXPERIENCE
            .iter()
            .rev()
            .filter(|e| e.company_key == company_key)
            .filter(|e| {
                if !has_content_filter {
                    // No content filters: show all projects in selected companies
                    return true;
                }
                // OR logic: show if the project matches ANY active content filter group
                let matches_project = !projects.is_empty()
                    && projects.contains(&e.project_key);
                let matches_role = !job_roles.is_empty()
                    && e.job_role_keys.iter().any(|r| job_roles.contains(r));
                let matches_skill = !skills.is_empty()
                    && e.skill_keys.iter().any(|s| skills.contains(s));
                let matches_tool = !tools.is_empty()
                    && e.tool_keys.iter().any(|t| tools.contains(t));
                matches_project || matches_role || matches_skill || matches_tool
            })
            .collect();

        if entries.is_empty() {
            continue;
        }

        if !has_any {
            html.push_str(&format!(
                "<div style=\"margin-bottom: 6px;\"><h3 style=\"margin: 0 0 8px; color: #333; font-size: 18px; border-bottom: 2px solid #667eea; padding-bottom: 3px;\">{}</h3></div>",
                esc(i18n.section_project_experience())
            ));
            has_any = true;
        }

        // Company header
        html.push_str(&format!(
            "<div style=\"margin-bottom: 8px; background: #f8f9fa; border-radius: 6px; padding: 6px 8px; border: 1px solid #e9ecef;\"><h4 style=\"margin: 0 0 4px; color: #667eea; font-size: 14px; font-weight: 700;\">{}</h4>",
            esc(i18n.item_label(company_key))
        ));

        for e in &entries {
            let project_label = esc(i18n.item_label(e.project_key));
            let roles: Vec<String> = e.job_role_keys.iter().map(|k| esc(i18n.item_label(k))).collect();
            let sk: Vec<String> = e.skill_keys.iter().map(|k| esc(i18n.item_label(k))).collect();
            let tl: Vec<String> = e.tool_keys.iter().map(|k| esc(i18n.item_label(k))).collect();

            html.push_str("<div style=\"padding: 3px 0; border-bottom: 1px solid #eee;\">");
            html.push_str(&format!(
                "<div style=\"display: flex; gap: 4px; align-items: baseline;\"><span style=\"font-size: 11px; color: #764ba2; font-weight: 600; min-width: 90px;\">{}</span><span style=\"font-size: 12px; color: #333; font-weight: 600;\">{}</span></div>",
                esc(e.date_interval), project_label
            ));

            if !roles.is_empty() {
                html.push_str(&format!(
                    "<div style=\"margin-top: 1px;\"><span style=\"font-size: 10px; color: #888;\">👤 </span><span style=\"font-size: 11px; color: #555;\">{}</span></div>",
                    roles.join(", ")
                ));
            }
            if !sk.is_empty() {
                html.push_str(&format!(
                    "<div style=\"margin-top: 1px;\"><span style=\"font-size: 10px; color: #888;\">⚙ </span><span style=\"font-size: 11px; color: #555;\">{}</span></div>",
                    sk.join(", ")
                ));
            }
            html.push_str(&format!(
                "<div style=\"margin-top: 1px;\"><span style=\"font-size: 10px; color: #888;\">🔧 </span><span style=\"font-size: 11px; color: #555;\">{}</span></div>",
                tl.join(", ")
            ));

            html.push_str("</div>");
        }

        html.push_str("</div>");
    }
}
