use super::UiI18n;

pub struct TibetanUi;

impl UiI18n for TibetanUi {
    fn tab_profile(&self) -> &'static str { "ངོ་སྤྲོད།" }
    fn tab_filter(&self) -> &'static str { "འཚག་གཞི།" }
    fn tab_display(&self) -> &'static str { "མངོན་པ།" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "འཁོར་ལོའི་ཞིབ་འཇུག་སློབ་དཔོན། འཕྲུལ་རིག་དང་གནས་ཚུལ་རིག་པ།" }
    fn profile_title(&self) -> &'static str { "མཉེན་ཆས་ཞིབ་འཇུག་པ།" }
    fn profile_location(&self) -> &'static str { "ཨོ་སི་ཐྲི་ཡ།" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "ལག་རྩལ་ཁྱད་ཆོས།" }
    fn section_countries(&self) -> &'static str { "རྒྱལ་ཁབ།" }
    fn section_languages(&self) -> &'static str { "སྐད་ཡིག་ཤེས་ཚད།" }
    fn section_companies(&self) -> &'static str { "ཚོང་ལས།" }
    fn section_certificates(&self) -> &'static str { "ལག་ཁྱེར།" }
    fn filter_select_all(&self) -> &'static str { "ཚང་མ་འདེམས།" }
    fn filter_clear_all(&self) -> &'static str { "ཚང་མ་གསལ།" }

    fn section_job_roles(&self) -> &'static str { "ལས་གནས།" }
    fn section_projects(&self) -> &'static str { "ལས་གཞི།" }
    fn section_tools(&self) -> &'static str { "ལག་ཆ།" }
    fn section_project_experience(&self) -> &'static str { "ལས་གཞིའི་ཉམས་མྱོང་།" }

    fn section_main_chars(&self) -> &'static str { "ངའི་ཁྱད་ཆོས་གཙོ་བོ།" }
    fn role_achievements_title(&self) -> &'static str { "གྲུབ་འབྲས་གཙོ་བོ།" }
    fn digital_skills_title(&self) -> &'static str { "གློག་རྩིས་ལག་རྩལ།" }
    fn digital_skills_text(&self) -> &'static str {
        "ཁྱབ་ཆེ།\n\n\
         OS: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         མཉེན་ཆས་སྒྲིག་ཆས། མེཁ་ཧྥའིལ། སྒྲིག་འཇུག་པ (C, C#, C++, Rust ཅུང་ཙམ།, ...), \
         འགྲེལ་བཤད་པ (Python, ...), ཡི་གེ་བཟོ་ཆས (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office སོགས་ཀྱང)། དྲ་འཚོལ་ཆས། དྲ་རྒྱའི་མཉེན་ཆས། \
         སྤྲིན་མཁོ་སྒྲུབ (Vultr, Oracle, ...)\n\
         རི་མོའི་མཉེན་ཆས། OpenSCAD (3D བཟོ་བཀོད)། Eagle (གློག་ལམ་བཟོ་བཀོད)། Gimp, \
         འཆར་ཡོལ་བཟུང་ཆས། པར་བཟོ་ཆས། ...\n\
         AI གཞི་རིམ་ཤེས་བྱ། DLT (བགོ་བཤའི་དེབ་ཐེར་ལག་རྩལ) ཟབ་མོའི་ཤེས་བྱ། Stellar དྲ་རྒྱ། \
         རང་འགུལ་གན་རྒྱ། ... དྲ་རྒྱ་སྒྲིག་གཞི། HTML5, CSS, JavaScript, \
         React ཅུང་ཙམ། NodeJS ཅུང་ཙམ། ...\n\n\
         མཉེན་ཆས། སྐད་རིགས། གཞི་རིམ་མ་ལག་བཅས་མགྱོགས་པར་སྦྱངས་ཐུབ།"
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NET ཚོད་ལྟའི་སྒྲིག་གཞི།",
             "རྗེས་སུ་ Bosch ནས Vector ལ་བཙོང་བ།"),
            ("SK24 སྒྲོན་མེ་བརྗེ་ཤོག་གི་མཉམ་སྒྲིག",
             "འགྲིམ་འགྲུལ་ཚོད་འཛིན་སྒྲོན་མེ་བརྗེ་ཤོག་གི་ནང་གི་བྱ་རིམ་གློག་དྲ་བའི་ sin རླབས་ལ་དུས་ཐོག་མཉམ་སྒྲིག",
             ),
            ("Vortexledger འཆར་གཞི།",
             "བརྗེ་རེས་ཚོང་ལས་ལ་གཞི་བཅོལ་བའི་ཁ་ཕྱེ་དེབ་ཐེར་དང་དཔལ་འབྱོར་འཆར་གཞི།"),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "འཚག་གཞིའི་ཤོག་ངོས་ནས་དོན་ཚན་འདེམས་ན། འདིར་ཞིབ་ཕྲ་མཐོང་ཐུབ།" }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (སྒྲིག་ཅན།)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/ཞབས་ཞུ་བ།)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",            "cryptocurrencies" => "གསང་བ་སྤྲོད་སྨངས་ / Open Ledger",            "multimedia" => "སྣ་མང་སྒྲིག་རིམ།",
            "system_design" => "མ་ལག་བཟོ་བཀོད།",
            "project_management" => "ལས་གཞི་འཛིན་སྐྱོང་།",
            "test_management" => "ཚོད་ལྟ་འཛིན་སྐྱོང་།",
            "automated_testing" => "རང་འགུལ་ཚོད་ལྟ།",
            "manual_testing" => "ལག་བསྟར་ཚོད་ལྟ།",
            "erp" => "ERP མ་ལག",
            "administration" => "མ་ལག་འཛིན་སྐྱོང་།",
            "leading" => "འགོ་ཁྲིད།",
            "auto_test_dev" => "རང་འགུལ་ཚོད་ལྟ་སྒྲིག་གཞི།",
            // Countries
            "hungary" => "ཧང་གྷ་རི།",
            "germany" => "འཇར་མན།",
            "austria" => "ཨོ་སི་ཁྲི་ཡ།",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "ཧང་གྷ་རི་སྐད།",
            "lang_german" => "འཇར་མན་སྐད།",
            "lang_english" => "དབྱིན་སྐད།",
            // Companies
            "mol" => "MOL AG (1993)",
            "bako" => "Bäko-Hungaria (1993)",
            "teamcom" => "Teamcom (1995–2001)",
            "vilati" => "Vilati (2001–2005)",
            "mediso" => "Mediso (2005)",
            "bosch" => "Bosch (2005–2010)",
            "porsche" => "Porsche Informatik (2010–2016)",
            "sigmatek" => "Sigmatek (2016)",
            "bitnok" => "Bitnök (2011–2024.05.08)",
            "telekom" => "Telekom (2022–2024)",
            "freelancer" => "རང་དབང་ལས་མི། (2024–2025)",
                        "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "སློབ་གྲྭ་ཆེན་མོའི་ལག་ཁྱེར།",
            "cert_pm" => "PM ལག་ཁྱེར (PMCC)",
            "cert_sql" => "གཞི་གྲངས་དང་ SQL གཞི་རིམ།",
            "cert_js" => "JavaScript ལག་ཁྱེར།",
            "cert_ai" => "AI ལས་བྱེད་སྒྲིག་རིམ།",
            "cert_driving" => "འགྲུལ་བཞུད་ལག་རྩལ་མཐོན་པོ།",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQB ཚོགས་འདུ།",
            "cert_presentation" => "འགྲེམས་སྟོན་ལག་རྩལ།",
            "cert_access" => "MS Access 2003 (བར་རིམ།)",
            "cert_canoe" => "CANoe གཞི་རིམ།",
            "cert_dotnet" => ".NET, C# སློབ་ཚན།",
            "cert_moderation" => "འཆམ་མཐུན — གཞི་རིམ།",
            "cert_daf" => "ཕྱིའི་སྐད་ཡིག་ལྟར་འཇར་མན་སྐད།",
            "cert_germanistik" => "རྒྱལ་སྤྱིའི་འཇར་མན་རིག་གཞུང་དབྱར་དུས་སློབ་སྐབས།",
            // Workplaces (Sankey)
            "wk_mol" => "MOL AG (1993)",
            "wk_bako" => "Bäko-Hungaria (1993)",
            "wk_teamcom" => "Teamcom (1995–2001)",
            "wk_vilati" => "Vilati (2001–2005)",
            "wk_mediso" => "Mediso (2005)",
            "wk_bosch" => "Bosch (2005–2010)",
            "wk_porsche" => "Porsche Informatik (2010–2016)",
            "wk_sigmatek" => "Sigmatek (2016)",
            "wk_bitnok" => "Bitnök (2011–2024.05.08)",
            "wk_telekom" => "Telekom (2022–2024)",
            "wk_freelancer" => "རང་དབང་ལས་མི། (2024–2025)",
                        "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "འཛིན་སྐྱོང་པ།",
            "jr_sw_dev" => "མཉེན་ཆས་སྒྲིག་པ།།བཟོ་བཀོད་པ།",
            "jr_dept_head" => "ལས་ཁུངས་འགན་འཛིན།།མ་ལག་བཟོ་བཀོད་པ།",
            "jr_tester" => "ཚོད་ལྟ་པ།",
            "jr_test_mgr" => "ཚོད་ལྟ་འཛིན་སྐྱོང་པ།",
            "jr_test_dev" => "ཚོད་ལྟ་སྒྲིག་པ།",
            "jr_project_mgr" => "ལས་གཞི་འཛིན་སྐྱོང་པ།",
            "jr_tutor" => "སྒེར་གྱི་དགེ་རྒན།",
                        "jr_idea_creator" => "བསམ་འཆར་གསར་གཏོད་པ།",
            "jr_investor" => "མ་རྩ་འཇོག་པ་པོ།",
            "jr_trader" => "ཉོ་ཚོང་པ།",
            "jr_moderator" => "མཐུན་སྒྲིག་པ།",
            // Projects (Sankey)
            "pj_labor" => "ཚོད་ལྟ་ཁང་།",
            "pj_erp_system" => "ERP མ་ལག",
            "pj_db_finance" => "Deutsche Bank ཁང་པའི་མ་རྩ།",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank དངུལ་གཙང་སྦྲའི་ཚོད་འཛིན།",
            "pj_junction" => "འཛོམས་སའི་ཚོད་འཛིན་ལག་ཆ།",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "སྨན་པའི་པར་རིས་བཟོ་བཀོད།",
            "pj_car_body" => "མོ་ཊའི་ལུས་པོའི་གློག་ཀླད།",
            "pj_dcdc" => "DC/DC གློག་བསྒྱུར་ཆས།",
            "pj_erp_bosch" => "ERP / ཐོན་ཁུངས་འཆར་གཞི།",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "ཐོག་འབག་མོ་ཊའི་ལུས་གློག་ཀླད།",
            "pj_test_tools" => "ཚོད་ལྟ་ལག་ཆའི་སྐར་བ།",
            "pj_window_lifter" => "སྒེའུ་ཁུང་འདེགས་ཆས།",
            "pj_contract" => "གན་རྒྱ (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "ཉོ་མཁན་ཤོག",
            "pj_e_billing" => "གློག་རྩིས་ཁྲ།",
            "pj_mein_auto" => "Mein-Auto མཉེན་ཆས།",
            "pj_mobil_car" => "འགྲུལ་འཕྲིན་མོ་ཊ་རྩིས་ལེན།",
            "pj_supplier_inv" => "མཁོ་སྒྲུབ་པའི་རྩིས་ཁྲ་ཚོད་འཛིན།",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Open Ledger སློབ་ཁྲིད། (ཧུང་གེ་རི)",
            "pj_ref2" => "གསང་བའི་སྤྲོད་སྨཾས་སློབ་ཁྲིད། (དབྱིན་ཇི)",
                        "pj_phase1_genesis" => "Bitcoin འགོ་འཛུགས།",
            "pj_phase2_altcoins" => "NXT, NEM དང་ Horizon",
            "pj_phase3_iota" => "IOTA གསར་འཛུགས་དུས་རབས།",
            "pj_phase4_rwa" => "Curtly, Byteball དང་ RWA",
            "pj_phase5_space" => "Vortexledger འགོ་འཛུགས།",
            "pj_phase6_stellar" => "Stellar Soroban དང་ ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "འཛིན་སྐྱོང་།",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C སྒྲིག་ཅན།",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/ཞབས་ཞུ་བ།",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "སྣ་མང་སྒྲིག་རིམ།",
            "ex_system_design" => "མ་ལག་བཟོ་བཀོད།",
            "ex_project_mgmt" => "ལས་གཞི་འཛིན་སྐྱོང་།",
            "ex_leading" => "འགོ་ཁྲིད།",
            "ex_manual_test" => "ལག་བསྟར་ཚོད་ལྟ།",
            "ex_auto_testing" => "རང་འགུལ་ཚོད་ལྟ།",
            "ex_auto_test_dev" => "རང་འགུལ་ཚོད་ལྟ་སྒྲིག་གཞི།",
            "ex_test_mgmt" => "ཚོད་ལྟ་འཛིན་སྐྱོང་།",
            // Main Characteristics
            "mc_strengths" => "ནུས་པ།",            "mc_weaknesses" => "ཉམས་ཆུང་།",            "mc_achievements" => "གྲུབ་འབྲས་གཙོ་བོ།",
            "mc_countries" => "རྒྱལ་ཁབ།",
            "mc_languages" => "སྐད་ཡིག་ཤེས་ཚད།",
            "mc_certificates" => "ལག་ཁྱེར།",
            "mc_digital_skills" => "གློག་རྩིས་ལག་རྩལ།",
            "mc_hobbies" => "དགའ་མོས།",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM སྐྱོན་བཅོས་ཆས།",
            "tl_dspace" => "dSPACE ཚོད་ལྟ་སྟེགས་བུ།",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Agilent ཚད་འཇལ་ཆས།",
            "tl_opentest" => "OpenTest (Bosch/Vector)",
            "tl_authors_dream" => "Author's Dream",
            "tl_authorware" => "Macromedia Authorware",
            "tl_python" => "Python",
            "tl_snow" => "ServiceNow (SNOW)",
            "tl_keil" => "Keil སྒྲིག་འཇུག་པ།",
            "tl_cosmic" => "Cosmic C སྒྲིག་འཇུག་པ།",
            "tl_gnu_cc" => "GNU C/C++ ལག་ཆའི་མཐུད་སྣེ།",
            "tl_tornado" => "Wind River Tornado IDE",
            "tl_java_sdk" => "Sun Java SDK",
            "tl_structured_text" => "Structured Text / LASAL",
            "tl_node_js" => "Node.js",
                        "tl_digital_skills" => "གློག་རྩིས་ལག་རྩལ་རྒྱ་ཆེ།",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "འགྲིམ་འགྲུལ་མ་ལག་དང་མོ་ཊའི་ ECU ཆེད་ཀྱི་མའིཀྲོ་ཚོད་འཛིན་གློག་ཤོག",
            "c_win_gui" => "C ཡིས་བཟོས་པའི་ Windows ཅོག་ངོས་མཉེན་ཆས།",
            "cpp_win_gui" => "C++ ཡིས་བཟོས་པའི་ Windows GUI མཉེན་ཆས།",
            "cpp_linux_server" => "C++ ཡིས་བཟོས་པའི་ Linux ཞབས་ཞུ་བ།",
            "csharp" => "C# (.NET) — ཚོད་ལྟ་ལག་ཆ། ERP, Prüfloader",
            "sql" => "གཞི་གྲངས་འདྲི་རྩད། ཉར་ཚགས་བྱ་རིམ།",
            "rust" => "Rust + Dioxus + WebAssembly དྲ་མཉེན་ཆས།",            "cryptocurrencies" => "DLT། གསང་བ་སྤྲོད་སྨངས། Stellar Network། Open Ledger འཆར་གཞི།",            "multimedia" => "སྣ་མང་དང་མཉམ་བྱེད་འགྲེམས་སྟོན།",
            "system_design" => "འགྲིམ་འགྲུལ་ཚོད་འཛིན་གྱི་མ་ལག་བཟོ་བཀོད།",
            "project_management" => "ཚོགས་ཆུང་འགོ་ཁྲིད་དང་ལས་གཞི་འཛིན་སྐྱོང་།",
            "test_management" => "ཚོད་ལྟའི་ཐབས་ལུགས། འཆར་གཞི། སྙན་ཐོ།",
            "automated_testing" => "རང་འགུལ་ HW/SW ཚོད་ལྟ་སྒྲིག་པ།",
            "manual_testing" => "ལས་འགན་ཚོད་ལྟ་དང་ཕྱིར་ལོག་ཚོད་ལྟ།",
            "erp" => "ཚོང་ལས་ཐོན་ཁུངས་འཆར་གཞིའི་མ་ལག",
            "administration" => "མ་ལག་དང་དྲ་རྒྱ་འཛིན་སྐྱོང་།",
            "leading" => "Vilati — མཉེན་ཆས་སྒྲིག་པའི་ལས་ཁུངས་འགོ་ཁྲིད།",
            "auto_test_dev" => "Bosch — རང་འགུལ་ཚོད་ལྟ་ལག་ཆ་སྒྲིག་པ།",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "རང་དབང་ལས་མི",
            "lang_hungarian" => "ཕ་སྐད།",
            "lang_german" => "སྔོན་མ་བློ་འཆམ་ཡོད། ཡུན་རིང་བཀོལ་མེད།",
            "lang_english" => "གཞི་རིམ་གླེང་མོལ། ལག་རྩལ་ཡིག་ཆ། གློག་འཕྲིན། གླེང་སྟེགས།",
            "mol" => "ཚོད་ལྟ་ཁང་མ་ལག་འཛིན་སྐྱོང་།",
            "bako" => "ERP མ་ལག་འཛིན་སྐྱོང་།",
            "teamcom" => "དངུལ་རྩའི་སྣ་མང་མཉེན་ཆས — Deutsche Bank, Citibank, C&L",
            "vilati" => "འཛོམས་སའི་ཚོད་འཛིན། སྒྲིག་ཅན C། ལས་ཁུངས་འགོ་ཁྲིད།",
            "mediso" => "སྨན་པའི་པར་རིས་བཟོ་བཀོད།",
            "bosch" => "མོ་ཊའི ECU སྒྲིག་པ་དང་ཚོད་ལྟ — ལུས་གློག་ཀླད། སྒེའུ་ཁུང་འདེགས་ཆས།",
            "porsche" => "ཚོང་འབྲེལ་འཛིན་སྐྱོང་མ་ལག — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — བཟོ་ལས་ཚོད་ལྟ་ལག་ཆ (C#)",
            "bitnok" => "སྦྲེལ་མཐུད་ལས་གཞི་འཛིན་སྐྱོང — VortexLedger",
            "telekom" => "GIS / GeoRoute འཛིན་སྐྱོང་།",
            "freelancer" => "རང་དབང་ལས་མི་གཞི་བཞག་ལས་ཀ\nsuperprof.hu, superprof.com",
                        "vortexledger" => "བགོ་བཤའི་དབུས་དངུལ་ཁང་། — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "ཞིབ་འཇུག་སློབ་དཔོན་གྱི་ལག་ཁྱེར།",
            "cert_pm" => "ལས་གཞི་འཛིན་སྐྱོང་ལག་ཁྱེར — PMCC",
            "cert_sql" => "གཞི་གྲངས་དང་ SQL གཞི་རིམ་སློབ་ཚན།",
            "cert_js" => "JavaScript སྒྲིག་པའི་ལག་ཁྱེར།",
            "cert_ai" => "AI ལས་བྱེད་སྒྲིག་རིམ་སློབ་ཚན།",
            "cert_driving" => "བདེ་འཇགས་ཀྱི་ཆེད་འགྲུལ་བཞུད་ལག་རྩལ་མཐོན་པོ།",
            "cert_scrum" => "Scrum — PORSCHE ནང་ཁུལ་སློབ་ཚན།",
            "cert_istqb" => "ISTQB ཚོགས་འདུ — Bosch ནང་ཁུལ་སློབ་ཚན།",
            "cert_presentation" => "འགྲེམས་སྟོན་ལག་རྩལ — Develor སློབ་ཚན།",
            "cert_access" => "MS Access 2003 (བར་རིམ) — Controll Training",
            "cert_canoe" => "CANoe གཞི་རིམ — VECTOR",
            "cert_dotnet" => ".NET, C# སློབ་ཚན — BME",
            "cert_moderation" => "འཆམ་མཐུན — གཞི་རིམ — Bosch ནང་ཁུལ།",
            "cert_daf" => "ཕྱིའི་སྐད་ཡིག་ལྟར་འཇར་མན་སྐད — Friedrich Schiller སློབ་གྲྭ་ཆེན་མོ (TEMPUS མཐོ་སློབ་གཟེངས་རྟགས།)",
            "cert_germanistik" => "རྒྱལ་སྤྱིའི་འཇར་མན་རིག་གཞུང་དབྱར་དུས་སློབ་སྐབས — FSU Jena",
            // Workplace hints
            "wk_mol" => "ཚོད་ལྟ་ཁང་མ་ལག་འཛིན་སྐྱོང་།",
            "wk_bako" => "ERP མ་ལག་འཛིན་སྐྱོང་།",
            "wk_teamcom" => "དངུལ་རྩའི་སྣ་མང་མཉེན་ཆས — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "འཛོམས་སའི་ཚོད་འཛིན། སྒྲིག་ཅན C། ལས་ཁུངས་འགོ་ཁྲིད།",
            "wk_mediso" => "སྨན་པའི་པར་རིས་བཟོ་བཀོད།",
            "wk_bosch" => "མོ་ཊའི ECU སྒྲིག་པ་དང་ཚོད་ལྟ — ལུས་གློག་ཀླད། སྒེའུ་ཁུང་འདེགས་ཆས།",
            "wk_porsche" => "ཚོང་འབྲེལ་འཛིན་སྐྱོང་མ་ལག — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — བཟོ་ལས་ཚོད་ལྟ་ལག་ཆ (C#)",
            "wk_bitnok" => "སྦྲེལ་མཐུད་ལས་གཞི་འཛིན་སྐྱོང — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute འཛིན་སྐྱོང་།",
            "wk_freelancer" => "རང་དབང་ལས་མིའི་དཔེ་དེབ་ལས་ཀ",
                        "wk_vortexledger" => "བགོ་བཤའི་དབུས་དངུལ་ཁང་། — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — ཐོག་འབག་མོ་ཊའི་ལུས་གློག་ཀླད། ཚོད་ལྟ་ལག་ཆ།",
            "jr_test_dev" => "Bosch — སྒེའུ་ཁུང་འདེགས་ཆས། ཐོག་འབག་མོ་ཊའི་ལུས་གློག་ཀླད།",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "རང་དབང་ལས་མི — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — ཚོད་ལྟ་ཁང་མ་ལག",
            "pj_erp_system" => "Bäko-Hungaria — ཚོང་ལས་ཐོན་ཁུངས་འཆར་གཞི།",
            "pj_db_finance" => "Teamcom — Deutsche Bank ཁང་པའི་མ་རྩ།",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — སྣ་མང་རྩོམ་སྒྲིག་ཆས།",
            "pj_citibank" => "Teamcom — དངུལ་གཙང་སྦྲའི་ཚོད་འཛིན།",
            "pj_junction" => "Vilati — འཛོམས་སའི་ཚོད་འཛིན།",
            "pj_btc5000" => "Vilati — འགྲིམ་འགྲུལ་ཚོད་འཛིན་ཆས།",
            "pj_sk24" => "Vilati — སྒྲོན་མེ་བརྗེ་ཤོག དུས་ཐོག་མཉམ་སྒྲིག",
            "pj_ocit" => "Vilati — ལས་ཁུངས་འགོ་ཁྲིད། OCIT ཚད་གཞི།",
            "pj_debrecen" => "Vilati — ལས་ཁུངས་འགོ་ཁྲིད། Debrecen ལས་གཞི།",
            "pj_medical" => "Mediso — སྨན་པའི་པར་རིས་བཟོ་བཀོད།",
            "pj_car_body" => "Bosch — མོ་ཊའི་ལུས་གློག་ཀླད། སྒྲིག་ཅན C",
            "pj_dcdc" => "Bosch — DC/DC གློག་བསྒྱུར་ཆས། སྒྲིག་ཅན C",
            "pj_erp_bosch" => "Bosch — ཐོན་ཁུངས་འཆར་གཞི། C#",
            "pj_test_designer" => "Bosch — ཚོད་ལྟ་བཟོ་བཀོད་ལག་ཆ། C#",
            "pj_test_net" => "Bosch — ཚོད་ལྟ་སྒྲིག་གཞི། C#",
            "pj_truck_body" => "Bosch — ཐོག་འབག་མོ་ཊའི་ལུས་གློག་ཀླད། ཚོད་ལྟ་འཛིན་སྐྱོང་།",
            "pj_test_tools" => "Bosch — ཚོད་ལྟ་ལག་ཆའི་སྐར་བ།",
            "pj_window_lifter" => "Bosch — སྒེའུ་ཁུང་འདེགས་ཆས། རང་འགུལ་ཚོད་ལྟ།",
            "pj_contract" => "Porsche — གན་རྒྱ་འཛིན་སྐྱོང། C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/ཞབས་ཞུ་བ།",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — ཉོ་མཁན་ཤོག C++ Linux/Windows",
            "pj_e_billing" => "Porsche — གློག་རྩིས་ཁྲ། C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto མཉེན་ཆས། C++ linux/ཞབས་ཞུ་བ།",
            "pj_mobil_car" => "Porsche — འགྲུལ་འཕྲིན་མོ་ཊ་རྩིས་ལེན། C++ linux/ཞབས་ཞུ་བ།",
            "pj_supplier_inv" => "Porsche — མཁོ་སྒྲུབ་པའི་རྩིས་ཁྲ། C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — བཟོ་ལས་ཚོད་ལྟ་ལག་ཆ། C#",
            "pj_vortexledger" => "Bitnök — སྦྲེལ་མཐུད་ཁ་ཕྱེ་དེབ་ཐེར།",
            "pj_georoute" => "Telekom — GIS/GeoRoute འཛིན་སྐྱོང་།",
            "pj_ref1" => "རང་དབང་ལས་མི — ཧུང་གེ་རི་སྒེར་གྱི་དགེ་རྒན\nhttps://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "རང་དབང་ལས་མི — ཨ་མེ་རི་ཀ་ནང་སྒེར་གྱི་དགེ་རྒན\nhttps://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — Bitcoin discovery, Greencoin PoW critique, mining https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (Estonian blockchain notary experiment)",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation founding member, M2M payment, DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly short blockchain, Byteball EMERALD & CHARM RWA tokens",
            "pj_phase5_space" => "Vortexledger — Vortexledger concept, 3+D, NASA Titan, Venus life, Kuiper Belt",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, ZSOZSO utility token, CYBERFORINT distributed currency https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — Windows ཅོག་ངོས་མཉེན་ཆས།",
            "ex_c_embedded" => "Vilati, Bosch — མའིཀྲོ་ཚོད་འཛིན་གློག་ཤོག",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linux ཞབས་ཞུ་བ།",
            "ex_csharp" => "Bosch, Sigmatek — .NET མཉེན་ཆས།",
            "ex_sql" => "Porsche — གཞི་གྲངས། ཉར་ཚགས་བྱ་རིམ།",
            "ex_multimedia" => "Teamcom — མཉམ་བྱེད་དངུལ་རྩའི་འགྲེམས་སྟོན།",
            "ex_system_design" => "Vilati — འགྲིམ་འགྲུལ་ཚོད་འཛིན་མ་ལག་བཟོ་བཀོད།",
            "ex_project_mgmt" => "Vilati, Bitnök — ལས་གཞི་འཛིན་སྐྱོང་།",
            "ex_leading" => "Vilati — མཉེན་ཆས་སྒྲིག་པའི་ལས་ཁུངས་འགོ་ཁྲིད།",
            "ex_manual_test" => "Bosch, Porsche — ལས་འགན་ཚོད་ལྟ་དང་ཕྱིར་ལོག་ཚོད་ལྟ།",
            "ex_auto_testing" => "Bosch — རང་འགུལ HW/SW ཚོད་ལྟ།",
            "ex_auto_test_dev" => "Bosch — རང་འགུལ་ཚོད་ལྟ་ལག་ཆ་སྒྲིག་པ།",
            "ex_test_mgmt" => "Bosch — ཚོད་ལྟའི་ཐབས་ལུགས། འཆར་གཞི། སྙན་ཐོ།",
            // Main Characteristics hints
            "mc_strengths" => "མཁས་དབང། འགོ་ཁྲིད། གནད་དོན་སེལ་བ།",            "mc_weaknesses" => "སེམས་འཛི༔་དང་ས་ག༔ས་མཐའ།",            "mc_achievements" => "Test.NET, SK24 མཉམ་སྒྲིག Vortexledger",
            "mc_countries" => "ཧང་གྷ་རི། འཇར་མན། ཨོ་སི་ཁྲི་ཡ། ཧྥ་ལོ་རི་ད ཨ་མེ་རི་ཀ",
            "mc_languages" => "ཧང་གྷ་རི་སྐད། འཇར་མན་སྐད། དབྱིན་སྐད།",
            "mc_certificates" => "ལག་ཁྱེར། PM, SQL, JavaScript, AI, འགྲུལ་བཞུད།",
            "mc_digital_skills" => "ཁྱབ་ཆེའི་གློག་རྩིས་ལག་རྩལ།",
            "mc_hobbies" => "པར་ལེན། རི་མོ། རྫ་མ། འགྲུལ་བཞུད་སོགས།",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — ཡིག་ཆ། འཆར་གཞི།",
            "tl_clearcase" => "Bosch — པར་གཞི་ཚོད་འཛིན།",
            "tl_clearquest" => "Bosch — སྐྱོན་རྗེས་འདེད།",
            "tl_doors" => "Bosch — དགོས་མཁོ་འཛིན་སྐྱོང་།",
            "tl_isystem" => "Bosch — མའིཀྲོ་ཚོད་འཛིན་སྐྱོན་བཅོས།",
            "tl_dspace" => "Bosch — HiL ཚོད་ལྟ།",
            "tl_ni_teststand" => "Bosch — རང་འགུལ་ཚོད་ལྟ།",
            "tl_ni_cvi" => "Bosch — ཕྱེད་རང་འགུལ་ཚོད་ལྟ།",
            "tl_agilent" => "Bosch — སྒེའུ་ཁུང་འདེགས་ཆས་ཚོད་ལྟའི་ཚད་འཇལ་ཆས།",
            "tl_opentest" => "Bosch — རང་འགུལ་ཚོད་ལྟ་ལག་ཆ (ད་ལྟ Vector)",
            "tl_authors_dream" => "Teamcom — སྣ་མང་རྩོམ་སྒྲིག་ཆས།",
            "tl_authorware" => "Teamcom — Citibank སྣ་མང་།",
            "tl_python" => "Bosch — TestDesigner ཡིག་རྒྱུགས།",
            "tl_snow" => "Telekom — ITSM ཐོ་འགོད་འཛིན་སྐྱོང་།",
            "tl_keil" => "Vilati — C167 མའིཀྲོ་ཚོད་སྒྲིག་འཇུག",
            "tl_cosmic" => "Bosch — མོ་ཊའི་མའིཀྲོ་སྒྲིག་འཇུག",
            "tl_gnu_cc" => "Vilati — Linux ཐོག་ OCIT གློག་ཤོག",
            "tl_tornado" => "Vilati — VxWorks དུས་ཐོག་སྒྲིག་པ།",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — བཟོ་ལས་ཚོད་འཛིན་སྒྲིག་རིམ།",
            "tl_node_js" => "Bitnök — ཁ་ཕྱེ་དེབ་ཐེར་ལག་ཆ།",
                        "tl_digital_skills" => "Bitnök, Vortexledger — blockchain དང་དཔལ་འབྱོར་ཁྱབ་ཆེའི་གློག་རྩིས་ལག་རྩལ།",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "PDF བཟོ།" }
    fn btn_export(&self) -> &'static str { "ཡི་གེ་ཕྱིར་འདྲེན།" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} འདི་ནས་མར། བདམས་པའི་རྣམ་གྲངས་ཚོས་མངོན་པ་ཤོག་ངོས་ཀྱི་ནང་དོན་ལ་ཚགས་མ་བཀོལ་གྱི་རེད! ཁྱེད་ཀྱིས་ལས་ཁུངས་ཀྱི་འདེམས་གསོ་བསྒྱུར་ན། འོག་གི་བདམས་སྒྲོམ་རྣམས་རང་འགུལ་གྱིས་གཙང་བཟོ་བྱེད་ཀྱི་རེད།" }

    fn weaknesses_modal_text(&self) -> &'static str { "ངའི་སྐོར་ལ་དོ་སྣང་བྱུང་ན། ང་ཚོས་གླེང་མོལ་བྱེད་ཐུབ་པའི་གདན་འདྲེན་ཞིག་ལ་རེ་སྒུག་བྱེད་ཀྱི་ཡོད། མི་མང་པོས་ངའི་ཞན་ཆ་ལ་བརྗོད་གཞི་བྱེད་སྲིད་པས། དེ་ཚོ་ཕྱི་ལ་བརྒྱུད་སྤེལ་མི་བྱེད་པ་གཏན་འཁེལ་བྱས་ཡོད། ངས་ཞན་ཆ་དེ་ཚོ་གབ་ཐུབ་ཅིང་འཛིན་སྐྱོང་བྱེད་ཐུབ། ང་སྦྱོང་བརྡར་ཐོབ་པའི་ PM དང་དོ་དམ་པ་ཞིག་ཡིན།" }

    fn role_section_label(&self) -> &'static str { "ལས་གནས།" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "རྩིས་ཁྲ་ཁ་ཕྱེ་བའི་བཟོ་བཀོད་པ་གཙོ་བོ།",
            "szm" => "མཉེན་ཆས་ཞིབ་འཇུག་པ།",
            "tm" => "ཚོད་ལྟ་འཛིན་སྐྱོང་པ།",
            "ca" => "ཁྱིམ་ཚང་གི་ཕ",
            "mt" => "སྒེར་གྱི་དགེ་རྒན།",
            "ic" => "བསམ་བློའི་གསར་གཏོད་པ / དགའ་མ།",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "རྩིས་ཁྲ་ཁ་ཕྱེ་བའི་བཟོ་བཀོད་པ་གཙོ་བོ།",
            "szm" => "མཉེན་ཆས་ཞིབ་འཇུག་པ།",
            "tm" => "ཚོད་ལྟ་འཛིན་སྐྱོང་པ།",
            "ca" => "ཁྱིམ་ཚང་གི་ཕ",
            "mt" => "སྒེར་གྱི་དགེ་རྒན།",
            "ic" => "བསམ་བློའི་གསར་གཏོད་པ / དགའ་མ།",
            _ => "མཉེན་ཆས་ཞིབ་འཇུག་པ།",
        }
    }
    fn role_target_title(&self) -> &'static str { "དམིགས་ཡུལ།" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "ཉམས་མྱོང་ཅན་གྱི་མཉེན་ཆས་ཞིབ་འཇུག་པ་ཞིག་ཡིན་པས། ཐོན་སྐྱེད་བདག་པོའི་ལས་གནས་ཀྱི་ནང་\
                ཐོན་སྐྱེད་དང་བྱ་རིམ་འཛིན་སྐྱོང་གི་ཉམས་མྱོང་རྒྱ་ཆེ་བ་བེད་སྤྱོད་བྱེད་པ་ནི་ངའི་དམིགས་ཡུལ་ཡིན། \
                ཉོ་མཁན་གྱི་བསམ་འཆར་དཔྱད་ཞིབ། མགྱོགས་པའི་སྒྲིག་ཐབས། མ་ལག་རིམ་པའི་བསམ་བློ་བཅས་ཀྱིས་\
                བཀོལ་མཁན་གྱི་ཉམས་མྱོང་སྐར་བ་བྱེད་རྒྱུ་ཡིན།",
            "szm" => "ལོ་བཅུ་ལྷག་གི་བཟོ་ལས་ཉམས་མྱོང་ཡོད་པའི་མཉེན་ཆས་ཞིབ་འཇུག་པ་ཞིག་ཡིན་པས \
                (ལྷག་པར་དུ C, C#, C++, SQL, སྒྲིག་ཅན་མ་ལག)། ཤེས་བྱ་དང་གསར་གཏོད་ཀྱི་གནད་དོན་\
                སེལ་ཐབས་ཀྱི་ནུས་པ་བེད་སྤྱོད་བྱེད་འདོད་ཡོད། \
                ཐོན་ཚད་མཐོ་པོའི་མཉེན་ཆས་ཐག་གཅོད་སྒྲིག་པ་བརྒྱུད་དེ་ལས་གཡོག་མཁན་གྱི་དཔལ་འབྱོར་ལས་འབྲས་ལ་\
                འབུལ་ལམ་བྱེད་པ་དང་། ལག་རྩལ་གསར་པའི་མཁས་དབང་རྒྱུན་མཐུད་ནས་རྒྱ་སྐྱེད་བྱེད་པ་ནི་\
                ངའི་དམིགས་ཡུལ་ཡིན།",
            "tm" => "ལོ་མང་པོའི་མཉེན་ཆས་སྒྲིག་པའི་རྒྱབ་ལྗོངས་ཡོད་པས། མ་ལག་ཕྱོགས་བསྡུས་ན་\
                ཚོད་ལྟ་འཛིན་སྐྱོང་གི་ཉམས་མྱོང་རྒྱ་ཆེ་བ་ཡོད། ཚོད་ལྟའི་བྱ་རིམ་གྱི་འཆར་གཞི། འཛིན་སྐྱོང། \
                རང་འགུལ་ཅན་བཟོ་བ། དེ་བཞིན་ཐོན་ཚད་ཁུངས་སྐྱེལ་བཅས་ཀྱི་མཁས་དབང་ཡོད། \
                ལག་བསྟར་ཚོད་ལྟ་དང་རང་འགུལ་ཚོད་ལྟ་གཉིས་ཀའི་ཐབས་ལུགས་ལ་མཁས།",
            "ca" => "མ་འོངས་པའི་རུས་རྒྱུད་ཀྱི་ཆེད་དུ་ང་ཚོའི་གཞི་རྟེན་འདི་སྲུང་སྐྱོབ་བྱེད་\
                པ། དེ་ཚོར་ཡང་ཚེ་ཚད་ཀྱི་འཚོ་བ་ཞིག་སྐྱེལ་བ་དང་། རང་བྱུང་དང་སྣོད་\
                བཅུད་ཚོ ― ང་ཚོའི་དངོས་ཡོད་ལ་ཡིད་དབང་འཕྲོག་པ་དང་རྙེད་པའི་གོ་སྐབས་ཡོད་པ་བྱེད་པ། \
                དེའི་ཆེད་དུ་ང་ལག་ཆ་ཡོད་ཚད་བེད་སྤྱོད་བྱེད་ཀྱི་ཡོད། དེ་ནི་ཚན་\
                རིག་གི་གསར་གཏོད། སྲིད་ཇུས་ཀྱི་འགུལ།סྤྱོན། ཡང་ན་ཚོགས་པའི་\
                མཉམ་ལས་ཡིན་རུང་། ང་ཚོའི་རིན་ཐང་ཚོ་ང་ཡི་བྱིས་པ་ཚོར་བརྒྱུད་\
                སྤྲོད་བྱེད་པ་གལ་ཆེན་པོ་རེད།",
            "mt" => "ང་དགེ་རྒན་གྱི་མི་རིགས་ལས་ཡིན། ང་ཚོའི་མེས་པོ István Finta་ནི \
                Marosvásárhely (Târgu Mureș) ནང་སལོབ་གྲའི་ཞིབ་འཇུག་ལ་འགན་འཁུར་བྱེད་པ \
                དང་ Kisbárkány དང་ Balatonakarattya ནང་སལོབ་སྤེལ་བྱེད — ཁོང་གི་དྲན་ \
                རྗེས་ Kisbárkány ནང་དེ་རིང་བཞིན་སྐྱོང་བྱེད། ང་འཔ་ István László \
                Finta ནི་གསེར་བཞོ་མཁས་པ དང་དགེ་རགན་ཡང་ཡིན། ཁོངགིས་ང་འམ་ \
                ལ་གསེར་བཞོ་སལོབ་སྤེལ་བྱེད། ཁ་ཆིག་ང་ཁོང་གི་པངག་པ་ལ་བཞག་ནས \
                ཁོང་གི་ལས་ཀ་བལྟ་ཆོག་བྱེད — བྱིས་པ་ལ་ར་འཛུག་ཡང་ལག་པར་ \
                མཆིན་བྱེད་ཆོག རདོ་རྐོས་དང་འཆིར་མཆིན་བྱེད། ལག་ \
                ལེན་རི་ཚ་དང་འཛུག་རི་མོ་ནི་ངའི་གོམས་པ་དང་འགྲོ་བ་ \
                འཁོར་བ་ཡིན། ང་འཀརི་རརི་ཀལརི་འཟིན་སྐབས་ ངའི་མཆེ་པོ \
                Ágiགི་སལོབ་གྲའི་འགྲོ་རིམ་གྱི་ཞིབ་འཇུག་བྐལ་བ། འགྲོ་རིམ་ \
                ནང་སབེད་པའི་གོ་སྐབས་ལ་དགའ་བྱེད་ཞིང་ འདི་ནི་ངའི་མ་འོངས་ \
                གྱི་བྱ་བའི་རྟེན་གཞི་བཞག་ཡིན། ཤེས་བྱ་བསྐུར་བྱེད་པ་ནི \
                གལ་ཆེ་རེད་ཡིན་པ་སལོབ་བྱེད། དང་འདོད་པ་བཞིན་ཁོང་གིས \
                སལོབ་ཆོག་གི་ཏབས་ཀྱང་སལོབ་བྱེད། Florida་གི་སྔོན་ལ་ང་ \
                གསང་བའི་སྤྲོད་སྨངས་ཀྱི་ཉམས་མྱོང་དང་ཤེས་བྱ་སལོབ་ \
                སྤེལ་ལ་ཡང་བེནཆས་བྱེད། སྐུ་འདྲེན་གྱི་འཇིག་རྟེན་འགོ་བའི \
                ངོ་མཚར་བའི་གསང་བ་ལ་གཞན་དགེ་བསྐུར་བྱེད།",
            "ic" => "མི་ཁ་ཆིག་ང་ལ་ཧ་ཅང་ཚོར་བ་ཆེན་པོ་ཅན་ཟེར་ཞིང་། གཞན་ཁ་ཆིག་ཧ་ཅང་མཁས་པ་ཟེར། \
                ངས་དངོས་གནས་ཚོར་བ་ཆེན་པོ་ཡོད — ང་རང་གི་གནད་དོན་དང་བསམ་བློ་ལ་མ་ཟད། \
                གཞན་གྱི་གནད་དོན་དང་བསམ་བློ་ལའང་ཡོད། གནད་དོན་གང་ཞིག་གིས་ང་ལ་འདི་ལྟར་ \
                ཕོག་ཚེ། ནང་དུ་སྐུད་པ་ཞིག་འགོ་ཚུགས་ཀྱིས། དངོས་གནས་ཀྱི་རྒྱུ་མཚན་འཚོལ་ཞིང་། \
                ཡུལ་འདི་ཡང་སྐུད་པ་དེའི་ཐོག་ནས་བལྟ་འགོ་ཚུགས།",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "ནུས་པ།" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("ཐོན་སྐྱེད་དང་བྱ་རིམ་འཛིན་སྐྱོང།",
                 "དངུལ་ཁང་དང་མོ་ཊའི་མ་ལག་སྣ་ཚོགས་སྒྲིག་པ། རྒྱབ་སྐྱོར། སྐར་བ་བཅས་ཀྱི་ཉམས་མྱོང་།"),
                ("དཔྱད་ཞིབ་ཀྱི་བསམ་བློ།",
                 "མཉེན་ཆས་དང་མཁྲེགས་ཆས་རིམ་པའི་སྒྲིག་རིམ་གྱི་གནད་དོན་ཕྱོགས་བསྡུས་སེལ་བ།"),
                ("ཞིབ་ཕྲ་དང་ཆ་ཚང་ཉམས་ཞིབ།",
                 "ཞིབ་ཕྲའི་ལས་ཀ་དང་ཡང་དག་པའི་ཡིག་ཆ།"),
                ("མཉམ་ལས་དང་འབྲེལ་ལམ།",
                 "སྒྲིག་པའི་ཚོགས་ཆུང་འགོ་ཁྲིད་དང་ལས་ཁུངས་ཕན་ཚུན་མཉམ་ལས་ཀྱི་ཉམས་མྱོང་།"),
                ("མགྱོགས་པའི་ཁོར་ཡུག",
                 "གློག་རྩིས་ཐོག་ཁ་དང་མགྱོགས་པའི་སྒྲིག་ཁོར་ཡུག་གི་ཤེས་བྱ།"),
            ],
            "szm" => &[
                ("མཉེན་ཆས་སྒྲིག་པ་དང་ཚོད་ལྟ།",
                 "C, C++, C# ཡི་ཉམས་མྱོང་རྒྱ་ཆེ། དུས་ཐོག་མ་ལག་མཉམ་སྒྲིག་དང་རང་འགུལ་ཚོད་ལྟ་སྒྲིག་གཞི་བཅས།"),
                ("མ་ལག་རིམ་པའི་བསམ་བློ།",
                 "འཁོར་ལོའི་ཞིབ་འཇུག་གི་རྒྱབ་ལྗོངས་ཀྱིས་མཁྲེགས་ཆས་རིམ་པའི་སྒྲིག་རིམ་དང་མེཁ་ཊྲོ་ནིཀ་མ་ལག་ཕྱོགས་བསྡུས་གོ་བ་ལ་རོགས།"),
                ("ལས་གཞི་འཛིན་སྐྱོང་དང་འགོ་ཁྲིད།",
                 "མཉེན་ཆས་སྒྲིག་པའི་ལས་ཁུངས་འགོ་ཁྲིད། མ་ལག་ཚོད་ལྟ་འགྲིག་སྒྲིག Scrum དང་ ISTQB ཐབས་ལུགས།"),
                ("ལག་རྩལ་གྱི་སྣ་མང་།",
                 "Linux, Windows, SQL, དྲ་རྒྱ་སྒྲིག་པ། DLT འཆར་གཞི་བཅས་ལ་མཁས།"),
                ("གནད་དོན་སེལ་བ།",
                 "མགྱོགས་པའི་སློབ་མ། སྐྱོན་བཅོས་དང་གནད་དོན་སེལ་བའི་ནུས་པ་ཡོད།"),
            ],
            "tm" => &[
                ("ཐོན་ཚད་ལ་དམིགས་པའི་ཐབས་ལུགས།",
                 "མཐོ་ཤོས་ཀྱི་ཆེད་ལས་ཚད་གཞི (ISTQB, Bosch ནང་ཁུལ་ཚད་གཞི) ལ་དམ་བཅའ།"),
                ("སྔོན་འགོག་གི་གནད་དོན་སེལ་བ།",
                 "རྩ་བའི་རྒྱུ་མཚན་དཔྱད་ཞིབ། མཐུན་སྒྲིག་ཡང་ན་ཐག་གཅོད་མཆོག་ཏུ་གྱུར་པ་འཚོལ་བ།"),
                ("དཔེ་ལག་དང་སྒྲིག་གཞི།",
                 "ཚོད་ལྟ་རང་འགུལ་ཅན་གྱི་ཆེད་ནང་ཁུལ་ཚོད་ལྟ་སྒྲིག་གཞི (དཔེར་ན Test.NET) བཟོ་བཀོད་དང་ལག་ལེན།"),
                ("དངོས་ཡོད་ཚོད་ལྟའི་ཐབས་ལུགས།",
                 "འཆར་གཞིའི་དུས་ཚོད་ནང་ཚོད་ལྟའི་ཁོར་ཡུག་ར་སྤྲོད་དང་ཚོད་ལྟའི་འབྲས་བུའི་དུས་ཚོད་མཐུན་སྒྲིག"),
            ],
            "ca" => &[
                ("བརྟན་པོ།",
                 "དམིགས་ཡུལ་སྒྲུབ་པའི་ཆེད་དུ་བརྟན་པོ་དང་ཐག་ཆོད་ཀྱི་ལམ་སྟོན།"),
                ("གཞན་ལ་གོ་བ།",
                 "ཁྱིམ་ཚང་དང་ཚོགས་པའི་ཁོངས་མི་ཚོར་སེམས་ཤུགས་དང་གཟིགས་པ།"),
                ("མི་རིགས་ཀྱི་སྙིང་རྗེ་ཟབ་མོ།",
                 "མིའི་རིན་ཐང་ལ་གུས་བརྩི་དང་མཐུན་འབྲེལ་གྱི་མཉམ་གནས་འཚོལ་བ།"),
                ("མཐུན་འགྲིག་གི་བསམ་བློ་དང་གསར་གཏོད།",
                 "འགྱུར་ལྡོག་ཅན་གྱི་བསམ་བློ་དང་ཉིན་རེའི་དཀའ་ངལ་ལ་གསར་གཏོད་ཀྱི་ཐབས་ལམ་འཚོལ་བ།"),
                ("མིག་གི་ཚོར་བ། ས་ཁམས་ཀྱི་འཛིན་སྟངས། སྙན་ཚིག་གི་ཚོར་བ།",
                 "མཛེས་སྡུག་དང་དབྱིབས་ལ་ཚོར་བ། དེ་ནི་དགའ་མོས་ཀྱི་བྱ་གཞག་ཁྲོད་ཀྱང་མངོན་ཡོད།"),
            ],
            "mt" => &[
                ("མཐོ་བའི་ལག་རྟསལ་རྗེས་འདེད་བྱེད་པའི་ཉམས་མྱོང།",
                 "ངའི་སལོབ་གྲའི་དགེ་རྒན (László Marx། གནམ་རིག་པ György Marx་གྱི་སྲས) \
                 ཉིད་ཤེས་པར་ངའི་ཡིད་ཆེས་མཐོ་བའི་ལག་རྟསལ་ལ་བསྐུལ་བྱེད། \
                 དེ་ནས་བཞུང་ང་འཕྲུལ་རིག་པའི་འཕེལ་འགྱུར་ཤེས་པར་རྗེས་འདེད་བྱེད། \
                 1983 ལ་ Kaffka Margit སལོབ་གྲའ་ནང་འཕྲུལ་རིག་པ་སལོབ་སྤེལ་བྱེད། \
                 HT1080Z (TRS80འི་ཧུང་གེ་རི་དཔེ)་གྱི་ Basic/Z80། 2011 ནས་བཞུང་ \
                 Fintech གསར་བའི་བྱ་གཞུགས་རྗེས་འདེད་བྱེད། དེ་དུས་ང་མིང་གྲགས་ \
                 ཆན་གྱི་འཕྲུལ་རིག་པར་འདི་བརྗོད་རྗེས་འདེད་བར་ཏག་བཞག་པ་བྱེད། \
                 ifinta དང་ ifinta66 ཞེས་གྟོ་ངོས་སྤེལ་བྱེད།"),
                ("བཟོད་པ་དང་སེམས་ཤུགས།",
                 "སློབ་མ་རེ་རེའི་སྦྱོང་བརྡར་གྱི་ཚད་ལ་གོ་ཁོགས་པ།"),
                ("ལག་ལེན་གྱི་ཐབས་ལམ།",
                 "ལག་ལེན་གྱི་སྦྱོང་བརྡར་དང་དངོས་ཡོད་ཀྱི་དཔེ་མཚོན་ལ་དམིགས་པ།"),
                ("འབྲེལ་ལམ་གྱི་ནུས་པ།",
                 "ཕྱོགས་བསྡུས་ཀྱི་ལག་རྩལ་འཆར་གཞི་གསལ་པོ་དང་གོ་བདེ་བར་བཤད་པ།"),
            ],
            "ic" => &[
                ("ཚོར་བ། གསར་གཏོད། བརྟན་པོ།",
                 "གནད་དོན་དང་བསམ་བློ་ལ་ཚོར་བ་ཆེན་པོ་ཡོད། གསར་གཏོད་ཀྱི་ཐག་གཅོད་འཚོལ་ཞིང་། དམིགས་ཡུལ་གྱི་ཆེད་དུ་བརྟན་པོས་ལས་ཀ་བྱེད།"),
                ("བཟོད་པ་དང་སེམས་ཤུགས།",
                 "གཞན་གྱི་གནད་དོན་དང་བསམ་བློ་གོ་བར་ཐབས་ལམ་འཚོལ་ཞིང་། མཉམ་ལས་སམ་རང་ཉིད་ཀྱིས་ཐག་གཅོད་སྒྲིག།"),
                ("འཕྲུལ་རིག་པའི་གཙུགས་འཛིན། ལག་ཆ། ལག་ལེན་གྱི་ཐབས་ལམ།",
                 "འཁོར་ལོའི་ཞིབ་འཇུག་གི་གཙུགས་འཛིན་དང་གློག་རིག་དང་འཕྲུལ་རིག་པའི་ཤེས་བྱ་ཟབ་མོ་ཡོད་པས། གནད་དོན་ཕྱོགས་བསྡུས་ལ་ལག་ལེན་གྱི་ཐག་གཅོད་འཚོལ་ཐུབ།"),
                ("འབྲེལ་ལམ་གྱི་ནུས་པ།",
                 "ཕྱོགས་བསྡུས་ཀྱི་འཆར་གཞི་གསལ་པོ་དང་གོ་བདེ་བར་ལྷུག་པ། ཡིག་ཆའི་བྱ་བའི་གུས་བརྩི་དང་རིག་གཞུང་མི་འདྲ་བའི་དགོས་མཁོ་ཤེས་པ།"),
                ("རྩ་བའི་ལག་རྩལ་གྱི་ཤེས་བྱ་དང་ལག་ལེན།",
                 "ཁ་ཆིག་གནད་དོན་ནག་པོ་བསུབས་རྗེས་མ་གཏོགས་གསལ་པོར་བྲི་མི་ཐུབ། གཞན་ཞིབ་ཕྲའི་ནང་དུ་འཁྲུག་སྐབས། ང་གྱིས་གོར་དིའུས་ཀྱི་མདུད་པའང་བསམ།"),
                ("རིག་གཞུང་སྣ་ཚོགས། མིག་ཆ་དུ་མ། ཚོགས་ཚོགས་ཀྱི་ལས་ཀ།",
                 "ཤར་ཕྱོགས་རིག་གཞུང། སྒྱུ་རྩལ། ཡུ་རོབ། ཨ་རི — ཁོར་ཡུག་མི་འདྲ་བ་ནས་ཀྱི་ཉམས་མྱོང་། གསར་པ་འཚོལ་བར་མེད་དུ་མི་རུང་།"),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "ཉམས་ཆུང་།" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("ཅུང་ཟད་དོ་སྣང་ :D ...", ""),
                // ("ལས་རོགས་ལ་ཡིད་ཆེས་ཧ་ཅང་བྱེད། ...",
                //  "... བྱ་བ་བླངས་པ་མི་སྒྲུབ་པ་ཧ་ཅང་ཕྱིས་པར་ཤེས་ཏེ་བསྒྱུར་དཀའ། \
                //  འདིས་ཚོགས་པའི་སེམས་ཤུགས་ལའང་གནོད། དེས་ན་ལས་གཞི་འཛིན་སྐྱོང་གི་ \
                //  ལག་ཆའི་རྣམ་གཞག་བེད་སྤྱོད་བྱེད་པར་འབད། རིགས་མཐུན་བསྐྱར་ཞིབ་ཡོངས་སུ་ \
                //  སྤེལ་བ་དང་། ཕྱོགས་ལྷུང་མེད་པར་སྤུས་ཚད་དང་ཆ་ཚང་དགོས་པ་བཤད།"),
                // ("ལས་རོགས་ལ་རོགས་རམ་ཧ་ཅང་བྱེད།",
                //  "མི་ཁ་ཤས་ཀྱིས་བཀོལ་སྤྱོད་བྱེད་ཅིང་། དེས་བདག་གི་བདེ་བ་འཇིག \
                //  དེ་ལྟར་བྱུང་ན་དཔོན་རིམ་གོང་མའི་རོགས་རམ་དང་བསླབ་བྱ་ལེན་ཤེས།"),
            ],
            _ => &[
                ("ཅུང་ཟད་དོ་སྣང་ :D ...", ""),
                // ("སེམས་འཛིང་འོག་གི་རང་བཞིན་ནི་བགེགས་འགོག",
                //  "སེམས་འཛིང་གི་རིགས་གསུམ་ལས་ང་ནི་བགེགས་འགོག་གི་རིགས་ཡིན་ཞིང་ \
                //  གནོན་ཤུགས་འོག་བསམ་གཞིག་ཀྱང་ལེགས་པར་བྱེད་མི་ཐུབ། འདི་བསྒྱུར་བར་ \
                //  འབད་བརྩོན་བྱས་ཡོད་ཅིང་སེམས་འཛིང་སྤངས་གནས་ཀྱི་ཐབས་ལམ་ཡོད།"),
                // ("མི་གཞན་གྱིས་བཞད་གད་བྱས་ན་ངོ་ཚ་བ། བར་སྐབས་ཁོང་ཁྲོ་ལངས། ...",
                //  "... ཁྱད་པར་དུ་གནས་སྟངས་དམའ་འབེབས་ཅན་ལ་ནུས་མེད་དུ་གྱུར་ན། \
                //  གླེན་ལྐུགས་དང་གནོད་སེམས་མཉམ་འབྲེལ་གྱིས་ཧ་ཅང་ཁོང་ཁྲོ་སྐྱེད། \
                //  སྟོབས་ཆེན་གྱིས་སྟོབས་ཆུང་ལ་དེ་ལྟར་བྱས་ན་ཡང་འདྲ་འཚམས་ཤིག་ཚོར། \
                //  ཡིན་ནའང་ལན་མི་བཟོད — བྱ་སྤྱོད་ལ་ཐེ་བྱུས་བྱེད།"),
                // ("མི་གཞན་གྱིས་བཞད་གད་བྱས་ན་ཁོང་ཁྲོ་ལངས། ...",
                //  "... ཁྱད་པར་དུ་གནས་སྟངས་དམའ་འབེབས་ཅན་ལ་ནུས་མེད་དུ་གྱུར་ན། \
                //  གླེན་ལྐུགས་དང་གནོད་སེམས་མཉམ་འབྲེལ་གྱིས་ཧ་ཅང་ཁོང་ཁྲོ་སྐྱེད། \
                //  སྟོབས་ཆེན་གྱིས་སྟོབས་ཆུང་ལ་དེ་ལྟར་བྱས་ན་ཡང་འདྲ་འཚམས་ཤིག་ཚོར། \
                //  ཡིན་ནའང་ལན་མི་བཟོད — བྱ་སྤྱོད་ལ་ཐེ་བྱུས་བྱེད།"),
                // ("སྤུས་ཚད་ཀྱི་མཐའ་ཚིག་ག་པར་ཡོད་མི་ཤེས།",
                //  "ལས་ཀ་ཧ་ཅང་བྱེད། འཆར་གཞི་བཟོ་བ་དང་། པར་གཞི་མང་པོ་བཟོས་ནས་ \
                //  རིམ་པས་གོང་འཕེལ་གཏོང་བར་འབད། བར་མཚམས་བཅད་ནས་ \
                //  བསམ་འཆར་ཧ་ཅང་གལ་ཆེར་བཟུང་། བར་སྐབས་ཧ་ཅང་ཡང་ :D"),
                // ("ཚང་མས་ང་ཤེས་པའི་ཡུལ་ཤེས་ཀྱི་ཡོད་སྙམ།",
                //  "ཧ་ཅང་མགྱོགས་པར་གསལ་བཤད་བྱེད་འདོད་བྱེད། མགྱོགས་སུ་འགྲོ་ཞིང་ \
                //  ཕ་རོལ་གྱིས་དུས་ཐོག་བརྡ་མ་བྱས་ན་རྒྱུན་ཤོར། སྦྱོང་བརྡར་ཐོབ་པའི་ \
                //  སྟེགས་འཛིན་པ་ཡིན་པས་འདི་སྤང་བར་འབད། ཕྱིར་དྲི་ཞིང་མདུན་སྐྱོད་ \
                //  ལ་དགོས་པའི་བསམ་འཆར་ལེན། བཟོད་སྒོམ་གྱིས་དལ་མོར་འགྲོ་ཐུབ།"),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "དགའ་མོས།" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(བྱིས་པའི་དུས་ནས་རི་མོ་འབྲི་བ། རི་མོ་རྱག་བ། གཟུགས་བརྙན་བྱེད་པ་ལ་དགའ་ཞིང་། འདི་ནི་ང་ཡི་བྱིས་པ་ཚོར་ཡང་སློབ་སྒྲུབ་བྱེད་ཀྱི་ཡོད།)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("པར་ལེན།", "gettyimages"),
            ("ཨ་ཁི་ལི་རི་མོ།", "Miami"),
            ("རྫ་མ་བཟོ་བ།", "བུ་ད་པེ་སི་ / ལོན་ཌོན།"),
            ("འགྲུལ་བཞུད། རི་བསྐྱོད།", ""),
            ("སྐར་མའི་རིག་པ།", ""),
            ("ཚལ་མ་བཟོ་བ།", ""),
            ("ཟས་རིག", ""),
            ("ཁང་པའི་རང་འགུལ།", ""),
            ("ཕུ་རུག་རྒྱག་པ།", "ལོ་འགའ་ཤས་ཀྱི་ནང་ཕུ་རུག་རྒྱག་པ་སློབ་བྱུང། ཁ་ཆིག་བྱེད་ཀྱི་ཡོད། དགོངས་དག"),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "འདི་ PWA མཉེན་ཆས་ཡིན \u{2014} དྲ་འཚོལ་ཆས་ནས་ཁྱེད་ཀྱི་ཁ་པར་གྱི་གཙོ་ངོས་ལ་ཉར་ཚགས་བྱས་ཏེ་ས་གནས་མཉེན་ཆས་ལྟར་བཀོལ་ཐུབ།"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "PDF འདི་དྲ་རྒྱའི་མཉེན་ཆས་འདིས་བཟོས་པ་ཡིན། (c) 2006 Finta István དང་ GitHub copilot མཉམ་ལས།"
    }
}
