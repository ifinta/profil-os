use super::UiI18n;

pub struct BurmeseUi;

impl UiI18n for BurmeseUi {
    fn tab_profile(&self) -> &'static str { "ကိုယ်ရေးအကျဉ်း" }
    fn tab_filter(&self) -> &'static str { "စစ်ထုတ်ရန်" }
    fn tab_display(&self) -> &'static str { "ပြသရန်" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "စက်မှုအင်ဂျင်နီယာဘွဲ့ရ၊ စက်ရုပ်နှင့် သတင်းအချက်အလက်ပညာ" }
    fn profile_title(&self) -> &'static str { "ဆော့ဖ်ဝဲအင်ဂျင်နီယာ" }
    fn profile_location(&self) -> &'static str { "ဩစတြီးယား" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "နည်းပညာကျွမ်းကျင်မှုများ" }
    fn section_countries(&self) -> &'static str { "နိုင်ငံများ" }
    fn section_languages(&self) -> &'static str { "ဘာသာစကားကျွမ်းကျင်မှု" }
    fn section_companies(&self) -> &'static str { "ကုမ္ပဏီများ" }
    fn section_certificates(&self) -> &'static str { "လက်မှတ်များ" }
    fn filter_select_all(&self) -> &'static str { "အားလုံးရွေးရန်" }
    fn filter_clear_all(&self) -> &'static str { "အားလုံးဖယ်ရှားရန်" }

    fn section_job_roles(&self) -> &'static str { "ရာထူးများ" }
    fn section_projects(&self) -> &'static str { "စီမံကိန်းများ" }
    fn section_tools(&self) -> &'static str { "ကိရိယာများ" }
    fn section_project_experience(&self) -> &'static str { "စီမံကိန်းအတွေ့အကြုံ" }

    fn section_main_chars(&self) -> &'static str { "ကျွန်ုပ်၏အဓိကလက္ခဏာများ" }
    fn role_achievements_title(&self) -> &'static str { "အဓိကအောင်မြင်မှုများ" }
    fn digital_skills_title(&self) -> &'static str { "ဒစ်ဂျစ်တယ်ကျွမ်းကျင်မှု" }
    fn digital_skills_text(&self) -> &'static str {
        "ကျယ်ပြန့်စွာ။\n\n\
         OS: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးကိရိယာများ၊ makefiles၊ compilers (C, C#, C++, Rust အနည်းငယ်၊ ...)၊ \
         interpreters (Python, ...)၊ စာသားတည်းဖြတ်ကိရိယာများ (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office နှင့်အလားတူ)၊ ဘရောက်ဇာများ၊ ဝဘ်အက်ပလီကေးရှင်းများ၊ \
         Cloud ဝန်ဆောင်မှုများ (Vultr, Oracle, ...)\n\
         ဂရပ်ဖစ်အက်ပလီကေးရှင်းများ၊ OpenSCAD (3D ဒီဇိုင်း)၊ Eagle (လျှပ်စစ်ပတ်လမ်းဒီဇိုင်း)၊ Gimp၊ \
         ဖန်သားပြင်ဖမ်းကိရိယာ၊ ဓာတ်ပုံတည်းဖြတ်ကိရိယာ၊ ...\n\
         AI အခြေခံဗဟုသုတ၊ DLT (ဖြန့်ဝေစာရင်းနည်းပညာ) အဆင့်မြင့်ဗဟုသုတ၊ Stellar Network၊ \
         စမတ်ကန်ထရက်များ၊ ... ဝဘ်ဖွံ့ဖြိုးရေးအခြေခံ၊ HTML5, CSS, JavaScript၊ \
         React အနည်းငယ်၊ NodeJS အနည်းငယ်၊ ...\n\n\
         အက်ပလီကေးရှင်းများ၊ ပရိုဂရမ်ဘာသာစကားများနှင့် လည်ပတ်မှုစနစ်များကို လျင်မြန်စွာကျွမ်းကျင်နိုင်ပါသည်။"
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NET စမ်းသပ်မှုဖွံ့ဖြိုးရေးမူဘောင်",
             "နောက်ပိုင်းတွင် Bosch မှ Vector သို့ရောင်းချခဲ့သည်။"),
            ("SK24 မီးခလုတ်ကတ်ထပ်တူညီမှု",
             "ယာဉ်အသွားအလာထိန်းချုပ်ရေးမီးခလုတ်ကတ်အတွင်းလုပ်ငန်းစဉ်များကို လျှပ်စစ်ဂရစ်၏ sine waves နှင့် real-time ထပ်တူညီအောင်ချိန်ညှိခြင်း။"),
            ("Vortexledger အယူအဆ",
             "ကုန်သွယ်ဖလှယ်ခြင်းအပေါ်အခြေခံသော ပွင့်လင်းစာရင်းနှင့် စီးပွားရေးအယူအဆ။"),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "စစ်ထုတ်ရန်တက်ဘ်တွင် အကြောင်းအရာများရွေးချယ်ပြီး ဤနေရာတွင် အသေးစိတ်ကြည့်ပါ။" }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (embedded)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/ဆာဗာ)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "ခရစ်ပတိုငွေကြေး / Open Ledger",
            "multimedia" => "မာလ်တီမီဒီယာ ပရိုဂရမ်ရေးဆွဲခြင်း",
            "system_design" => "စနစ်ဒီဇိုင်း",
            "project_management" => "စီမံကိန်းစီမံခန့်ခွဲမှု",
            "test_management" => "စမ်းသပ်မှုစီမံခန့်ခွဲမှု",
            "automated_testing" => "အလိုအလျောက်စမ်းသပ်ခြင်း",
            "manual_testing" => "လက်ဖြင့်စမ်းသပ်ခြင်း",
            "erp" => "ERP စနစ်များ",
            "administration" => "စနစ်စီမံခန့်ခွဲမှု",
            "leading" => "ခေါင်းဆောင်မှု",
            "auto_test_dev" => "အလိုအလျောက်စမ်းသပ်မှုဖွံ့ဖြိုးရေး",
            // Countries
            "hungary" => "ဟန်ဂေရီ",
            "germany" => "ဂျာမနီ",
            "austria" => "ဩစတြီးယား",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "ဟန်ဂေရီဘာသာ",
            "lang_german" => "ဂျာမန်ဘာသာ",
            "lang_english" => "အင်္ဂလိပ်ဘာသာ",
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
            "freelancer" => "လွတ်လပ်ခေါင်းစဉ် (2024–2025)",
                        "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "တက္ကသိုလ်ဘွဲ့လက်မှတ်",
            "cert_pm" => "PM လက်မှတ် (PMCC)",
            "cert_sql" => "ဒေတာဘေ့စ်နှင့် SQL အခြေခံ",
            "cert_js" => "JavaScript လက်မှတ်",
            "cert_ai" => "AI Agent ဖြင့် ပရိုဂရမ်ရေးဆွဲခြင်း",
            "cert_driving" => "အဆင့်မြင့်မောင်းနှင်နည်းပညာ",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQB ဆွေးနွေးပွဲ",
            "cert_presentation" => "တင်ပြမှုနည်းပညာများ",
            "cert_access" => "MS Access 2003 (အလယ်အလတ်)",
            "cert_canoe" => "CANoe အခြေခံ",
            "cert_dotnet" => ".NET, C# သင်တန်း",
            "cert_moderation" => "ညှိနှိုင်းမှု — အခြေခံ",
            "cert_daf" => "နိုင်ငံခြားဘာသာအဖြစ် ဂျာမန်စာ",
            "cert_germanistik" => "နိုင်ငံတကာ ဂျာမန်လေ့လာမှု နွေရာသီသင်တန်း",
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
            "wk_freelancer" => "လွတ်လပ်ခေါင်းစဉ် (2024–2025)",
                        "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "စီမံခန့်ခွဲသူ",
            "jr_sw_dev" => "ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးသမား၊ ဗိသုကာပညာရှင်",
            "jr_dept_head" => "ဌာနမှူး၊ စနစ်ဗိသုကာပညာရှင်",
            "jr_tester" => "စမ်းသပ်သူ",
            "jr_test_mgr" => "စမ်းသပ်မှုမန်နေဂျာ",
            "jr_test_dev" => "စမ်းသပ်မှုဖွံ့ဖြိုးရေးသမား",
            "jr_project_mgr" => "စီမံကိန်းမန်နေဂျာ",
            "jr_tutor" => "ပုဂ္ဂလိကဆရာ",
                        "jr_idea_creator" => "အိုင်ဒီယာဖန်တီးသူ",
            "jr_investor" => "ရင်းနှီးမြှုပ်နှံသူ",
            "jr_trader" => "ကုန်သွယ်သူ",
            "jr_moderator" => "ဆွေးနွေးညှိနှိုင်းသူ",
            // Projects (Sankey)
            "pj_labor" => "ဓာတ်ခွဲခန်း",
            "pj_erp_system" => "ERP စနစ်",
            "pj_db_finance" => "Deutsche Bank အဆောက်အအုံငွေကြေး",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank ငွေကြေးခဝါချမှုတိုက်ဖျက်ရေး",
            "pj_junction" => "မီးပွိုင့်ထိန်းချုပ်ကိရိယာ",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "ဆေးဘက်ပုံရိပ်ဖမ်းယူခြင်း",
            "pj_car_body" => "ကားကိုယ်ထည်ကွန်ပျူတာ",
            "pj_dcdc" => "DC/DC ပြောင်းလဲကိရိယာ",
            "pj_erp_bosch" => "ERP / အရင်းအမြစ်စီစဉ်ခြင်း",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "ထရပ်ကားကိုယ်ထည်ကွန်ပျူတာ",
            "pj_test_tools" => "စမ်းသပ်ကိရိယာများတိုးတက်အောင်ပြုလုပ်ခြင်း",
            "pj_window_lifter" => "ပြတင်းပေါက်မ",
            "pj_contract" => "စာချုပ် (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "ဝယ်သူကတ်များ",
            "pj_e_billing" => "အီလက်ထရောနစ်ငွေတောင်းခံလွှာ",
            "pj_mein_auto" => "Mein-Auto အက်ပ်",
            "pj_mobil_car" => "မိုဘိုင်းကားလွှဲပြောင်းယူခြင်း",
            "pj_supplier_inv" => "ပေးသွင်းသူငွေတောင်းခံလွှာထိန်းချုပ်မှု",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Open Ledger သင်ကြားမှု (ဟန်ဂေရီ)",
            "pj_ref2" => "ခရစ်ပတို သင်ကြားမှု (အင်္ဂလိပ်)",
                        "pj_phase1_genesis" => "Bitcoin အစပြုခေတ်",
            "pj_phase2_altcoins" => "NXT၊ NEM နှင့် Horizon",
            "pj_phase3_iota" => "IOTA တည်ထောင်ခေတ်",
            "pj_phase4_rwa" => "Curtly၊ Byteball နှင့် RWA",
            "pj_phase5_space" => "Vortexledger အစပြုခေတ်",
            "pj_phase6_stellar" => "Stellar Soroban နှင့် ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "စီမံခန့်ခွဲမှု",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embedded",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/ဆာဗာ",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "မာလ်တီမီဒီယာ ပရိုဂရမ်ရေးဆွဲခြင်း",
            "ex_system_design" => "စနစ်ဒီဇိုင်း",
            "ex_project_mgmt" => "စီမံကိန်းစီမံခန့်ခွဲမှု",
            "ex_leading" => "ခေါင်းဆောင်မှု",
            "ex_manual_test" => "လက်ဖြင့်စမ်းသပ်ခြင်း",
            "ex_auto_testing" => "အလိုအလျောက်စမ်းသပ်ခြင်း",
            "ex_auto_test_dev" => "အလိုအလျောက်စမ်းသပ်မှုဖွံ့ဖြိုးရေး",
            "ex_test_mgmt" => "စမ်းသပ်မှုစီမံခန့်ခွဲမှု",
            // Main Characteristics
            "mc_strengths" => "အားသာချက်များ",
            "mc_weaknesses" => "အားနည်းချက်များ",
            "mc_achievements" => "အဓိကအောင်မြင်မှုများ",
            "mc_countries" => "နိုင်ငံများ",
            "mc_languages" => "ဘာသာစကားကျွမ်းကျင်မှု",
            "mc_certificates" => "လက်မှတ်များ",
            "mc_digital_skills" => "ဒစ်ဂျစ်တယ်ကျွမ်းကျင်မှု",
            "mc_hobbies" => "ဝါသနာများ",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM Debugger",
            "tl_dspace" => "dSPACE Test Tower",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Agilent ကိရိယာများ",
            "tl_opentest" => "OpenTest (Bosch/Vector)",
            "tl_authors_dream" => "Author's Dream",
            "tl_authorware" => "Macromedia Authorware",
            "tl_python" => "Python",
            "tl_snow" => "ServiceNow (SNOW)",
            "tl_keil" => "Keil Compiler",
            "tl_cosmic" => "Cosmic C Compiler",
            "tl_gnu_cc" => "GNU C/C++ Toolchain",
            "tl_tornado" => "Wind River Tornado IDE",
            "tl_java_sdk" => "Sun Java SDK",
            "tl_structured_text" => "Structured Text / LASAL",
            "tl_node_js" => "Node.js",
                        "tl_digital_skills" => "ကျယ်ပြန့်သော ဒစ်ဂျစ်တယ်ကျွမ်းကျင်မှု",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "ယာဉ်အသွားအလာစနစ်များနှင့် မော်တော်ကား ECU များအတွက် မိုက်ခရိုကွန်ထရိုလာ firmware",
            "c_win_gui" => "C ဖြင့် Windows desktop အက်ပလီကေးရှင်းများ",
            "cpp_win_gui" => "C++ ဖြင့် Windows GUI အက်ပလီကေးရှင်းများ",
            "cpp_linux_server" => "C++ ဖြင့် Linux ဆာဗာဖွံ့ဖြိုးရေး",
            "csharp" => "C# (.NET) — စမ်းသပ်ကိရိယာများ၊ ERP၊ Prüfloader",
            "sql" => "ဒေတာဘေ့စ် queries၊ stored procedures",
            "rust" => "Rust + Dioxus + WebAssembly ဝဘ်အက်ပ်များအတွက်",
            "cryptocurrencies" => "DLT၊ ခရစ်ပတိုငွေကြေး၊ Stellar Network၊ ပွင့်လင်းစာရင်းအယူအဆများ",
            "multimedia" => "မာလ်တီမီဒီယာနှင့် အပြန်အလှန်တင်ပြမှုများ",
            "system_design" => "ယာဉ်အသွားအလာထိန်းချုပ်ရေးအတွက် ဗိသုကာနှင့် စနစ်ဒီဇိုင်း",
            "project_management" => "အဖွဲ့များဦးဆောင်ခြင်းနှင့် စီမံကိန်းများစီမံခန့်ခွဲခြင်း",
            "test_management" => "စမ်းသပ်မဟာဗျူဟာ၊ အစီအစဉ်ရေးဆွဲခြင်းနှင့် အစီရင်ခံခြင်း",
            "automated_testing" => "အလိုအလျောက် HW/SW စမ်းသပ်မှုဖွံ့ဖြိုးရေး",
            "manual_testing" => "လုပ်ဆောင်ချက်နှင့် regression စမ်းသပ်ခြင်း",
            "erp" => "လုပ်ငန်းအရင်းအမြစ်စီစဉ်မှုစနစ်များ",
            "administration" => "စနစ်နှင့် ကွန်ရက်စီမံခန့်ခွဲမှု",
            "leading" => "Vilati — ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးဌာနခေါင်းဆောင်မှု",
            "auto_test_dev" => "Bosch — အလိုအလျောက်စမ်းသပ်ကိရိယာဖွံ့ဖြိုးရေး",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "လွတ်လပ်ခေါင်းစဉ်",
            "lang_hungarian" => "မိခင်ဘာသာစကား",
            "lang_german" => "ယခင်စကားပြောနိုင်ခဲ့သော်လည်း ကြာရှည်အသုံးမပြုတော့ပါ",
            "lang_english" => "အခြေခံစကားပြော၊ နည်းပညာစာပေ၊ အီးမေးလ်၊ ချက်တင်",
            "mol" => "ဓာတ်ခွဲခန်းစနစ်စီမံခန့်ခွဲမှု",
            "bako" => "ERP စနစ်စီမံခန့်ခွဲမှု",
            "teamcom" => "ငွေကြေးဆိုင်ရာ မာလ်တီမီဒီယာဆော့ဖ်ဝဲ — Deutsche Bank, Citibank, C&L",
            "vilati" => "ယာဉ်အသွားအလာမီးပွိုင့်ထိန်းချုပ်မှု၊ embedded C၊ ဌာနခေါင်းဆောင်မှု",
            "mediso" => "ဆေးဘက်ပုံရိပ်ဖမ်းယူခြင်း",
            "bosch" => "မော်တော်ကား ECU ဖွံ့ဖြိုးရေးနှင့် စမ်းသပ်မှု — ကိုယ်ထည်ကွန်ပျူတာများ၊ ပြတင်းပေါက်မ",
            "porsche" => "ကိုယ်စားလှယ်စီမံခန့်ခွဲမှုစနစ် — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — စက်မှုစမ်းသပ်ကိရိယာ C# ဖြင့်",
            "bitnok" => "Blockchain စီမံကိန်းစီမံခန့်ခွဲမှု — VortexLedger",
            "telekom" => "GIS / GeoRoute စီမံခန့်ခွဲမှု",
            "freelancer" => "လွတ်လပ်ခေါင်းစဉ်ရည်ညွှန်းလုပ်ငန်း — superprof.hu, superprof.com",
                        "vortexledger" => "ဖြန့်ဝေဗဟိုဘဏ် — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "အင်ဂျင်နီယာဘွဲ့",
            "cert_pm" => "စီမံကိန်းစီမံခန့်ခွဲမှုလက်မှတ် — PMCC",
            "cert_sql" => "ဒေတာဘေ့စ်နှင့် SQL အခြေခံသင်တန်း",
            "cert_js" => "JavaScript ဖွံ့ဖြိုးရေးလက်မှတ်",
            "cert_ai" => "AI Agent ဖြင့် ပရိုဂရမ်ရေးဆွဲခြင်းသင်တန်း",
            "cert_driving" => "ဘေးကင်းလုံခြုံရေးအတွက် အဆင့်မြင့်မောင်းနှင်နည်းပညာ",
            "cert_scrum" => "Scrum — PORSCHE ပြင်ပသင်တန်း",
            "cert_istqb" => "ISTQB ဆွေးနွေးပွဲ — Bosch ပြင်ပသင်တန်း",
            "cert_presentation" => "တင်ပြမှုနည်းပညာများ — Develor သင်တန်း",
            "cert_access" => "MS Access 2003 (အလယ်အလတ်) — Controll Training",
            "cert_canoe" => "CANoe အခြေခံ — VECTOR",
            "cert_dotnet" => ".NET, C# သင်တန်း — BME",
            "cert_moderation" => "ညှိနှိုင်းမှု — အခြေခံ — Bosch ပြင်ပ",
            "cert_daf" => "နိုင်ငံခြားဘာသာအဖြစ် ဂျာမန်စာ — Friedrich Schiller တက္ကသိုလ် Jena (TEMPUS ပညာသင်ဆု)",
            "cert_germanistik" => "နိုင်ငံတကာ ဂျာမန်လေ့လာမှု နွေရာသီသင်တန်း — FSU Jena",
            // Workplace hints
            "wk_mol" => "ဓာတ်ခွဲခန်းစနစ်စီမံခန့်ခွဲမှု",
            "wk_bako" => "ERP စနစ်စီမံခန့်ခွဲမှု",
            "wk_teamcom" => "ငွေကြေးဆိုင်ရာ မာလ်တီမီဒီယာဆော့ဖ်ဝဲ — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "ယာဉ်အသွားအလာမီးပွိုင့်ထိန်းချုပ်မှု၊ embedded C၊ ဌာနခေါင်းဆောင်မှု",
            "wk_mediso" => "ဆေးဘက်ပုံရိပ်ဖမ်းယူခြင်း",
            "wk_bosch" => "မော်တော်ကား ECU ဖွံ့ဖြိုးရေးနှင့် စမ်းသပ်မှု — ကိုယ်ထည်ကွန်ပျူတာများ၊ ပြတင်းပေါက်မ",
            "wk_porsche" => "ကိုယ်စားလှယ်စီမံခန့်ခွဲမှုစနစ် — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — စက်မှုစမ်းသပ်ကိရိယာ C# ဖြင့်",
            "wk_bitnok" => "Blockchain စီမံကိန်းစီမံခန့်ခွဲမှု — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute စီမံခန့်ခွဲမှု",
            "wk_freelancer" => "လွတ်လပ်ခေါင်းစဉ်ရည်ညွှန်းလုပ်ငန်း",
                        "wk_vortexledger" => "ဖြန့်ဝေဗဟိုဘဏ် — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — ထရပ်ကားကိုယ်ထည်ကွန်ပျူတာ၊ စမ်းသပ်ကိရိယာများ",
            "jr_test_dev" => "Bosch — ပြတင်းပေါက်မ၊ ထရပ်ကားကိုယ်ထည်ကွန်ပျူတာ",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "လွတ်လပ်ခေါင်းစဉ် — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — ဓာတ်ခွဲခန်းစနစ်",
            "pj_erp_system" => "Bäko-Hungaria — လုပ်ငန်းအရင်းအမြစ်စီစဉ်မှု",
            "pj_db_finance" => "Teamcom — Deutsche Bank အဆောက်အအုံငွေကြေး",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — မာလ်တီမီဒီယာတည်းဖြတ်ကိရိယာ",
            "pj_citibank" => "Teamcom — ငွေကြေးခဝါချမှုတိုက်ဖျက်ရေး",
            "pj_junction" => "Vilati — ယာဉ်အသွားအလာမီးပွိုင့်ထိန်းချုပ်မှု",
            "pj_btc5000" => "Vilati — ယာဉ်အသွားအလာထိန်းချုပ်ကိရိယာ",
            "pj_sk24" => "Vilati — မီးခလုတ်ကတ်၊ real-time ထပ်တူညီမှု",
            "pj_ocit" => "Vilati — ဌာနခေါင်းဆောင်မှု၊ OCIT စံနှုန်း",
            "pj_debrecen" => "Vilati — ဌာနခေါင်းဆောင်မှု၊ Debrecen စီမံကိန်း",
            "pj_medical" => "Mediso — ဆေးဘက်ပုံရိပ်ဖမ်းယူခြင်း",
            "pj_car_body" => "Bosch — ကားကိုယ်ထည်ကွန်ပျူတာ၊ C embedded",
            "pj_dcdc" => "Bosch — DC/DC ပြောင်းလဲကိရိယာ၊ C embedded",
            "pj_erp_bosch" => "Bosch — အရင်းအမြစ်စီစဉ်ခြင်း၊ C#",
            "pj_test_designer" => "Bosch — စမ်းသပ်ဒီဇိုင်းကိရိယာ၊ C#",
            "pj_test_net" => "Bosch — စမ်းသပ်မှုဖွံ့ဖြိုးရေးမူဘောင်၊ C#",
            "pj_truck_body" => "Bosch — ထရပ်ကားကိုယ်ထည်ကွန်ပျူတာ၊ စမ်းသပ်မှုစီမံခန့်ခွဲမှု",
            "pj_test_tools" => "Bosch — စမ်းသပ်ကိရိယာများတိုးတက်အောင်ပြုလုပ်ခြင်း",
            "pj_window_lifter" => "Bosch — ပြတင်းပေါက်မ၊ အလိုအလျောက်စမ်းသပ်ခြင်း",
            "pj_contract" => "Porsche — စာချုပ်စီမံခန့်ခွဲမှု၊ C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/ဆာဗာ",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — ဝယ်သူကတ်များ၊ C++ Linux/Windows",
            "pj_e_billing" => "Porsche — အီလက်ထရောနစ်ငွေတောင်းခံလွှာ၊ C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto အက်ပ်၊ C++ linux/ဆာဗာ",
            "pj_mobil_car" => "Porsche — မိုဘိုင်းကားလွှဲပြောင်းယူခြင်း၊ C++ linux/ဆာဗာ",
            "pj_supplier_inv" => "Porsche — ပေးသွင်းသူငွေတောင်းခံလွှာ၊ C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — စက်မှုစမ်းသပ်ကိရိယာ၊ C#",
            "pj_vortexledger" => "Bitnök — blockchain ပွင့်လင်းစာရင်း",
            "pj_georoute" => "Telekom — GIS/GeoRoute စီမံခန့်ခွဲမှု",
            "pj_ref1" => "လွတ်လပ်ခေါင်းစဉ် — ဟန်ဂေရီပုဂ္ဂလိကဆရာ\nhttps://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "လွတ်လပ်ခေါင်းစဉ် — အမေရိကတွင်ပုဂ္ဂလိကသင်ကြားမှု\nhttps://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — Bitcoin ရှာဖွေတွေ့ရှိမှု၊ Greencoin PoW ဝေဖန်ချက်၊ မိုင်နင်း https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (Estonian blockchain notary စမ်းသပ်မှု)",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation တည်ထောင်အဖွဲ့ဝင်, M2M ငွေပေးချေမှု, DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly short blockchain၊ Byteball EMERALD နှင့် CHARM RWA token များ",
            "pj_phase5_space" => "Vortexledger — Vortexledger အယူအဆ, 3+D, NASA Titan, Venus ဘဝ, Kuiper Belt",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, ZSOZSO utility token, CYBERFORINT ဖြန့်ဝေငွေကြေး https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — Windows desktop အက်ပလီကေးရှင်းများ",
            "ex_c_embedded" => "Vilati, Bosch — မိုက်ခရိုကွန်ထရိုလာ firmware",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linux ဆာဗာ",
            "ex_csharp" => "Bosch, Sigmatek — .NET အက်ပလီကေးရှင်းများ",
            "ex_sql" => "Porsche — ဒေတာဘေ့စ်၊ stored procedures",
            "ex_multimedia" => "Teamcom — အပြန်အလှန်ငွေကြေးတင်ပြမှုများ",
            "ex_system_design" => "Vilati — ယာဉ်အသွားအလာထိန်းချုပ်ရေးစနစ်ဒီဇိုင်း",
            "ex_project_mgmt" => "Vilati, Bitnök — စီမံကိန်းစီမံခန့်ခွဲမှု",
            "ex_leading" => "Vilati — ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးဌာနခေါင်းဆောင်မှု",
            "ex_manual_test" => "Bosch, Porsche — လုပ်ဆောင်ချက်နှင့် regression စမ်းသပ်ခြင်း",
            "ex_auto_testing" => "Bosch — အလိုအလျောက် HW/SW စမ်းသပ်ခြင်း",
            "ex_auto_test_dev" => "Bosch — အလိုအလျောက်စမ်းသပ်ကိရိယာဖွံ့ဖြိုးရေး",
            "ex_test_mgmt" => "Bosch — စမ်းသပ်မဟာဗျူဟာ၊ အစီအစဉ်ရေးဆွဲခြင်းနှင့် အစီရင်ခံခြင်း",
            // Main Characteristics hints
            "mc_strengths" => "ကျွမ်းကျင်မှု၊ ခေါင်းဆောင်မှုနှင့် ပြဿနာဖြေရှင်းခြင်း",            "mc_weaknesses" => "စစ်ဖိအားစီမံခန့်ခြဲမှုနှင့် ကိုယ်ပိုင်အကန့်အသတ်များ",            "mc_achievements" => "Test.NET, SK24 ထပ်တူညီမှု, Vortexledger",
            "mc_countries" => "ဟန်ဂေရီ၊ ဂျာမနီ၊ ဩစတြီးယား၊ Florida (US)",
            "mc_languages" => "ဟန်ဂေရီ၊ ဂျာမန်၊ အင်္ဂလိပ်",
            "mc_certificates" => "ဘွဲ့လက်မှတ်၊ PM, SQL, JavaScript, AI, မောင်းနှင်မှု",
            "mc_digital_skills" => "ကျယ်ပြန့်သောဒစ်ဂျစ်တယ်ကျွမ်းကျင်မှု",
            "mc_hobbies" => "ဓာတ်ပုံ၊ ပန်းချီ၊ မြေထည်၊ ခရီးသွားခြင်းစသည်",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — မှတ်တမ်းပြုစုခြင်း၊ စီစဉ်ခြင်း",
            "tl_clearcase" => "Bosch — ဗားရှင်းထိန်းချုပ်မှု",
            "tl_clearquest" => "Bosch — ချို့ယွင်းချက်ခြေရာခံ",
            "tl_doors" => "Bosch — လိုအပ်ချက်စီမံခန့်ခွဲမှု",
            "tl_isystem" => "Bosch — မိုက်ခရိုကွန်ထရိုလာ debugging",
            "tl_dspace" => "Bosch — HiL စမ်းသပ်ခြင်း",
            "tl_ni_teststand" => "Bosch — အလိုအလျောက်စမ်းသပ်ခြင်း",
            "tl_ni_cvi" => "Bosch — တစ်ပိုင်းအလိုအလျောက်စမ်းသပ်ခြင်း",
            "tl_agilent" => "Bosch — ပြတင်းပေါက်မစမ်းသပ်မှုကိရိယာများ",
            "tl_opentest" => "Bosch — အလိုအလျောက်စမ်းသပ်ကိရိယာ (ယခု Vector)",
            "tl_authors_dream" => "Teamcom — မာလ်တီမီဒီယာတည်းဖြတ်ကိရိယာ",
            "tl_authorware" => "Teamcom — Citibank မာလ်တီမီဒီယာ",
            "tl_python" => "Bosch — TestDesigner scripts",
            "tl_snow" => "Telekom — ITSM လက်မှတ်ဖြတ်ခြင်း",
            "tl_keil" => "Vilati — C167 မိုက်ခရိုကွန်ထရိုလာ compiler",
            "tl_cosmic" => "Bosch — မော်တော်ကားမိုက်ခရို compiler",
            "tl_gnu_cc" => "Vilati — Linux ပေါ်တွင် OCIT firmware",
            "tl_tornado" => "Vilati — VxWorks real-time ဖွံ့ဖြိုးရေး",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — စက်မှုထိန်းချုပ်ကိရိယာ ပရိုဂရမ်ရေးဆွဲခြင်း",
            "tl_node_js" => "Bitnök — ပွင့်လင်းစာရင်းကိရိယာများ",
                        "tl_digital_skills" => "Bitnök, Vortexledger — blockchain နှင့် စီးပွားရေးတစ်လျှောက် ကျယ်ပြန့်သော ဒစ်ဂျစ်တယ်ကျွမ်းကျင်မှု",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "PDF ဖန်တီးရန်" }
    fn btn_export(&self) -> &'static str { "စာသားများထုတ်ယူရန်" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} ဤနေရာမှစ၍ ရွေးချယ်ထားသော အရာများသည် ပြသမှုတဘ်၏ အကြောင်းအရာကို စစ်ထုတ်ပါသည်! ကုမ္ပဏီရွေးချယ်မှုကို ပြောင်းလဲပါက အောက်ပါ checkbox များကို အလိုအလျောက် ရှင်းလင်းပါမည်။" }

    fn weaknesses_modal_text(&self) -> &'static str { "ကျွန်ုပ်အကြောင်း ပိုမိုသိရှိလိုပါက စကားပြောနိုင်ရန် ဖိတ်ကြားမှုကို စောင့်မျှော်နေပါသည်။ လူအများက ကျွန်ုပ်၏ အားနည်းချက်များကို အသုံးချနိုင်သောကြောင့် အများပြည်သူရှေ့တွင် မျှဝေခြင်းမပြုလိုပါ။ ဤအားနည်းချက်များကို ဖုံးကွယ်ပြီး ကိုင်တွယ်တတ်ပါသည်။ ကျွန်ုပ်သည် လေ့ကျင့်ထားသော PM နှင့် စီမံခန့်ခွဲသူတစ်ဦးဖြစ်ပါသည်။" }

    fn role_section_label(&self) -> &'static str { "ရာထူး" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "စီနီယာ ပွင့်လင်းလယ်ဂျာ ဗိသုကာပညာရှင်",
            "szm" => "ဆော့ဖ်ဝဲအင်ဂျင်နီယာ",
            "tm" => "စမ်းသပ်မှုမန်နေဂျာ",
            "ca" => "မိသားစုဖခင်",
            "mt" => "ပုဂ္ဂလိကဆရာ",
            "ic" => "အတွေးအမျင်ဖန်တီးသူ / မျူ့စ်",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "စီနီယာ ပွင့်လင်းလယ်ဂျာ ဗိသုကာပညာရှင်",
            "szm" => "ဆော့ဖ်ဝဲအင်ဂျင်နီယာ",
            "tm" => "စမ်းသပ်မှုမန်နေဂျာ",
            "ca" => "မိသားစုဖခင်",
            "mt" => "ပုဂ္ဂလိကဆရာ",
            "ic" => "အတွေးအမျင်ဖန်တီးသူ / မျူ့စ်",
            _ => "ဆော့ဖ်ဝဲအင်ဂျင်နီယာ",
        }
    }
    fn role_target_title(&self) -> &'static str { "ရည်မှန်းချက်" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "အတွေ့အကြုံရှိသော ဆော့ဖ်ဝဲအင်ဂျင်နီယာတစ်ဦးအနေဖြင့်၊ ကျွန်ုပ်၏ ကျယ်ပြန့်သော \
                ထုတ်ကုန်နှင့် လုပ်ငန်းစဉ်စီမံခန့်ခွဲမှုအတွေ့အကြုံကို ထုတ်ကုန်ပိုင်ရှင်ရာထူးတွင် \
                အသုံးချရန် ရည်မှန်းပါသည်။ ဝယ်သုံးသူတုံ့ပြန်ချက်ခွဲခြမ်းစိတ်ဖြာခြင်း၊ \
                agile ဖွံ့ဖြိုးရေးအလေ့အကျင့်များနှင့် စနစ်အဆင့်တွေးခေါ်မှုတို့ဖြင့် \
                အသုံးပြုသူအတွေ့အကြုံကို ပိုမိုကောင်းမွန်အောင် ပြုလုပ်ရန် ရည်ရွယ်ပါသည်။",
            "szm" => "ဆယ်စုနှစ်ကျော် စက်မှုအတွေ့အကြုံရှိသော ဆော့ဖ်ဝဲအင်ဂျင်နီယာတစ်ဦးအနေဖြင့် \
                (အထူးသဖြင့် C, C#, C++, SQL, embedded စနစ်များ)၊ ကျွန်ုပ်၏ ဗဟုသုတနှင့် \
                ဆန်းသစ်တီထွင်သော ပြဿနာဖြေရှင်းနိုင်စွမ်းကို အသုံးချလိုပါသည်။ \
                အရည်အသွေးမြင့်ဆော့ဖ်ဝဲဖြေရှင်းချက်များဖွံ့ဖြိုးရေးမှတစ်ဆင့် \
                အလုပ်ရှင်၏စီးပွားရေးအောင်မြင်မှုကို ပံ့ပိုးရန်နှင့် နည်းပညာသစ်များတွင် \
                ကျွမ်းကျင်မှုကို စဉ်ဆက်မပြတ်တိုးချဲ့ရန် ရည်မှန်းပါသည်။",
            "tm" => "ဆယ်စုနှစ်များစွာ ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးနောက်ခံရှိသဖြင့်၊ ရှုပ်ထွေးသောစနစ်များတွင် \
                ကျယ်ပြန့်သော စမ်းသပ်မှုစီမံခန့်ခွဲမှုအတွေ့အကြုံရှိပါသည်။ ကျွန်ုပ်၏ ကျွမ်းကျင်မှုသည် \
                စမ်းသပ်ခြင်းလုပ်ငန်းစဉ်များ စီစဉ်ခြင်း၊ စီမံခန့်ခွဲခြင်းနှင့် \
                အလိုအလျောက်စနစ်ဖြစ်အောင်ပြုလုပ်ခြင်းအပြင် အရည်အသွေးအာမခံချက်ကို \
                လွှမ်းခြုံပါသည်။ လက်ဖြင့်နှင့် အလိုအလျောက်စမ်းသပ်ခြင်းနည်းစနစ်များတွင် ကျွမ်းကျင်ပါသည်။",
            "ca" => "အနာဂတ်မျိုးဆက်များအတွက် ကျွန်ုပ်တို့၏ကမ္ဘာမြေကို ကာကွယ်ရန်၊ \
                သူတို့လည်း အောင်မြင်သောဘဝကိုနေထိုင်နိုင်ပြီး သဘာဝနှင့် စကြာဝဠာများကို \
                အံ့ဩချီးကျူးကာ ရှာဖွေလေ့လာနိုင်ရန် — ကျွန်ုပ်တို့၏ အမှန်တရား။ \
                နည်းပညာဆန်းသစ်တီထွင်မှု၊ နိုင်ငံရေးလှုပ်ရှားမှု သို့မဟုတ် \
                အသိုက်အဝန်းပူးပေါင်းဆောင်ရွက်မှုဟူသော ကိရိယာတိုင်းကို \
                အသုံးပြုပါသည်။ ကျွန်ုပ်တို့၏ တန်ဖိုးများကို ကျွန်ုပ်၏ကလေးများထံ \
                လက်ဆင့်ကမ်းပေးရန် အရေးကြီးပါသည်။",
            "mt" => "ကျွန်ုပ်သည် ဆရာမိသားစုမှ ဆင်းသက်လာပါသည်။ ကျွန်ုပ်၏ အဘိုး István Finta သည် \
                Marosvásárhely (Târgu Mureș) ရှိ ကျောင်းများကို ကြီးကြပ်ရန် တာဝန်ပေးခြင်းခံရပြီး \
                Kisbárkány နှင့် Balatonakarattya တွင် ဆရာအဖြစ် ဆောင်ရွက်ခဲ့သည် — သူ၏ \
                အမှတ်တရကို Kisbárkány တွင် ယနေ့တိုင် ထိန်းသိမ်းထားပါသည်။ ကျွန်ုပ်၏ ဖခင် \
                István László Finta သည် ရွှေပန်းထိမ်ဆရာကြီးဖြစ်ပြီး ဆရာလည်းဖြစ်သည်။ \
                သူသည် ကျွန်ုပ်၏ မိခင်ကို ရွှေပန်းထိမ်ပညာသင်ကြားပေးခဲ့ပြီး တစ်ခါတစ်ရံ \
                ကျွန်ုပ်ကိုလည်း ဒူးပေါ်တွင် ထိုင်စေကာ သူ၏လုပ်ငန်းကို ကြည့်ခွင့်ပေးခဲ့သည် — \
                ကလေးဘဝကတည်းက ဂဟေဆော်ခြင်း သို့မဟုတ် စက်ကို လည်ပတ်ကြည့်ရှုခွင့်ပင် ရခဲ့သည်။ \
                မြေထည်ပြုလုပ်ခြင်းနှင့် acrylic ပန်းချီဆွဲခြင်းသည်လည်း မိဘများထံမှ \
                ဆက်ခံရသော လက်ကျွမ်းကျင်မှုကြောင့် ကျွန်ုပ်၏ ဝါသနာများ ဖြစ်လာခဲ့ပြီး \
                ကျွန်ုပ်၏ ကလေးများထံ လက်ဆင့်ကမ်းပေးခဲ့ပါသည်။ ဖတ်တတ်သောအခါ ကျွန်ုပ်၏ \
                အဒေါ် Ági ၏ algorithms ဆိုင်ရာ တက္ကသိုလ်မှတ်စုများကို ဖတ်ခဲ့ပြီး \
                algorithms ထဲတွင် ပုန်းကွယ်နေသော ဖြစ်နိုင်ခြေများကို နှစ်သက်ခဲ့ကာ \
                ၎င်းသည် ကျွန်ုပ်၏ နောင်အသက်မွေးဝမ်းကျောင်းအတွက် အခြေခံချပေးခဲ့ပါသည်။ \
                ဗဟုသုတ လက်ဆင့်ကမ်းပေးခြင်း မည်မျှအရေးကြီးကြောင်းနှင့် \
                စိတ်အားထက်သန်စွာ သင်ယူနည်းကိုလည်း နားလည်ခဲ့ပါသည်။ Florida မတိုင်မီ \
                ခရစ်ပတိုငွေကြေးနယ်ပယ်တွင် ရရှိခဲ့သော အတွေ့အကြုံနှင့် ဗဟုသုတကို \
                သင်ကြားရေးတွင်လည်း အသုံးချရန် ဆုံးဖြတ်ခဲ့ပြီး ဤကမ္ဘာ၏ \
                အံ့ဩဖွယ်ရာနှင့် ကြောက်မက်ဖွယ်ရာ လျှို့ဝှက်ချက်များကို \
                အခြားသူများထံ မိတ်ဆက်ပေးရန် ရည်ရွယ်ပါသည်။",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "အားသာချက်များ" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("ထုတ်ကုန်နှင့် လုပ်ငန်းစဉ်စီမံခန့်ခွဲမှု",
                 "ဘဏ်လုပ်ငန်းနှင့် မော်တော်ကားစနစ်အမျိုးမျိုး ဖွံ့ဖြိုးရေး၊ ပံ့ပိုးရေးနှင့် အကောင်းဆုံးဖြစ်အောင်ပြုလုပ်ခြင်း အတွေ့အကြုံ။"),
                ("ခွဲခြမ်းစိတ်ဖြာတွေးခေါ်မှု",
                 "ရှုပ်ထွေးသော ဆော့ဖ်ဝဲနှင့် ဟာ့ဒ်ဝဲအဆင့် ပရိုဂရမ်ရေးဆွဲခြင်းလုပ်ငန်းများ ဖြေရှင်းခြင်း။"),
                ("တိကျမှုနှင့် အသေးစိတ်ဂရုပြုမှု",
                 "ဂရုတစိုက်လုပ်ဆောင်ခြင်းနှင့် တိကျသော စာရွက်စာတမ်းပြုစုခြင်း။"),
                ("ပူးပေါင်းဆောင်ရွက်မှုနှင့် ဆက်သွယ်ရေး",
                 "ဖွံ့ဖြိုးရေးအဖွဲ့များ ဦးဆောင်ခြင်းနှင့် ဌာနစုံပူးပေါင်းဆောင်ရွက်ခြင်း အတွေ့အကြုံ။"),
                ("Agile ပတ်ဝန်းကျင်",
                 "ဒစ်ဂျစ်တယ်ချန်နယ်များနှင့် agile ဖွံ့ဖြိုးရေးပတ်ဝန်းကျင်များ ဗဟုသုတ။"),
            ],
            "szm" => &[
                ("ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးနှင့် စမ်းသပ်ခြင်း",
                 "C, C++, C# တွင် ကျယ်ပြန့်သော အတွေ့အကြုံ၊ real-time စနစ်ထပ်တူညီမှုနှင့် အလိုအလျောက်စမ်းသပ်မူဘောင်ဖွံ့ဖြိုးရေး အပါအဝင်။"),
                ("စနစ်အဆင့်တွေးခေါ်မှု",
                 "စက်မှုအင်ဂျင်နီယာနောက်ခံက ဟာ့ဒ်ဝဲအဆင့်ပရိုဂရမ်ရေးဆွဲခြင်းနှင့် ရှုပ်ထွေးသော mechatronic စနစ်များ နားလည်ရာတွင် ပံ့ပိုးပေးသည်။"),
                ("စီမံကိန်းစီမံခန့်ခွဲမှုနှင့် ခေါင်းဆောင်မှု",
                 "ဆော့ဖ်ဝဲဖွံ့ဖြိုးရေးဌာနများ ဦးဆောင်ခြင်း၊ စနစ်စမ်းသပ်မှုညှိနှိုင်းခြင်း၊ Scrum နှင့် ISTQB နည်းစနစ်များ။"),
                ("နည်းပညာမျိုးစုံ",
                 "Linux, Windows, SQL, ဝဘ်ဖွံ့ဖြိုးရေးနှင့် DLT အယူအဆများတွင် ကျွမ်းကျင်မှု။"),
                ("ပြဿနာဖြေရှင်းခြင်း",
                 "လျင်မြန်စွာသင်ယူသူ၊ debugging နှင့် troubleshooting ကျွမ်းကျင်မှု ထူးချွန်သူ။"),
            ],
            "tm" => &[
                ("အရည်အသွေးကိုဦးတည်သော ချဉ်းကပ်မှု",
                 "အမြင့်ဆုံးပရော်ဖက်ရှင်နယ်စံနှုန်းများ (ISTQB, Bosch ပြင်ပစံနှုန်းများ) ကို ကတိကဝတ်ပြုခြင်း။"),
                ("ကြိုတင်ကာကွယ်သော ပြဿနာဖြေရှင်းခြင်း",
                 "စနစ်ကျသော မူလအကြောင်းရင်းခွဲခြမ်းစိတ်ဖြာမှု၊ အကောင်းဆုံးဖြေရှင်းချက် သို့မဟုတ် အပေးအယူရှာဖွေခြင်း။"),
                ("ရှေ့ပြေးပုံစံများနှင့် မူဘောင်များ",
                 "စမ်းသပ်မှုအလိုအလျောက်စနစ်အတွက် ပြင်ပစမ်းသပ်မူဘောင်များ (ဥပမာ Test.NET) ဒီဇိုင်းနှင့် အကောင်အထည်ဖော်ခြင်း။"),
                ("လက်တွေ့ကျသော စမ်းသပ်မဟာဗျူဟာ",
                 "စီစဉ်ရာတွင် စမ်းသပ်ပတ်ဝန်းကျင်အတည်ပြုခြင်းကို စမ်းသပ်ရလဒ်ထုတ်လုပ်ရေးအချိန်ဇယားနှင့် ညှိနှိုင်းခြင်း။"),
            ],
            "ca" => &[
                ("ဇွဲရှိခြင်း",
                 "ရည်မှန်းချက်များ အောင်မြင်ရန် စိတ်ရှည်ပြီး ခိုင်မာသော ချဉ်းကပ်မှု။"),
                ("အခြားသူများကို နားလည်ခြင်း",
                 "မိသားစုနှင့် အသိုက်အဝန်းအဖွဲ့ဝင်များအပေါ် စာနာမှုနှင့် ပွင့်လင်းစိတ်။"),
                ("နက်ရှိုင်းသော လူသားချင်းစာနာမှု",
                 "လူ့တန်ဖိုးများကို လေးစားခြင်းနှင့် သဟဇာတဖြစ်သော အတူတကွ နေထိုင်မှု ရှာဖွေခြင်း။"),
                ("အပေးအယူလိုလားမှုနှင့် ဖန်တီးနိုင်စွမ်း",
                 "ပြောင်းလွယ်ပြင်လွယ် တွေးခေါ်မှုနှင့် နေ့စဉ်စိန်ခေါ်မှုများအတွက် ဖန်တီးသော ဖြေရှင်းချက်များ ရှာဖွေခြင်း။"),
                ("အမြင်အာရုံ၊ နေရာပြင်ဆင်နိုင်စွမ်း၊ အလှအပအာရုံခံစားမှု",
                 "အလှတရားနှင့် ပုံသဏ္ဍာန်ကို အာရုံခံစားနိုင်မှု၊ ဝါသနာလုပ်ဆောင်မှုများတွင်လည်း ထင်ဟပ်သည်။"),
            ],
            "mt" => &[
                ("ခေတ်မီနည်းပညာများ လိုက်နာခြင်းတွင် ကျွမ်းကျင်မှု",
                 "ကျွန်ုပ်၏ အထက်တန်းကျောင်းဆရာ (László Marx, ရူပဗေဒပညာရှင် György Marx ၏ သား) က \
                 ခေတ်မီနည်းပညာများကို သတိရှိရှိ လိုက်နာရန် နှိုးဆော်ခဲ့သည်။ ထိုအချိန်မှစ၍ \
                 ကွန်ပျူတာပညာ၏ ဆင့်ကဲဖြစ်စဉ်ကို သတိရှိရှိ လိုက်နာခဲ့သည်။ 1983 တွင် \
                 Kaffka Margit အထက်တန်းကျောင်းတွင် ကွန်ပျူတာပညာ သင်ကြားခဲ့ပြီးဖြစ်သည်။ \
                 HT1080Z (TRS80 ၏ ဟန်ဂေရီမူ) အတွက် Basic/Z80။ 2011 မှစ၍ \
                 ပေါ်ထွက်လာသော Fintech လုပ်ငန်းကို လိုက်နာခဲ့သည်။ ifinta နှင့် ifinta66 \
                 အမည်များဖြင့် ထုတ်ဝေခဲ့သည်။"),
                ("စိတ်ရှည်မှုနှင့် စာနာမှု",
                 "တစ်ဦးချင်းစီ၏ သင်ယူနှုန်းကို ထည့်သွင်းစဉ်းစားခြင်းနှင့် ပုဂ္ဂိုလ်ရေး သင်ကြားမှု။"),
                ("လက်တွေ့ကျသော ချဉ်းကပ်မှု",
                 "တကယ့်စီမံကိန်းအတွေ့အကြုံပေါ်အခြေခံ၍ အသုံးချနိုင်သော ဗဟုသုတ လက်ဆင့်ကမ်းပေးခြင်း။"),
                ("ဆက်သွယ်ရေးကျွမ်းကျင်မှု",
                 "ရှုပ်ထွေးသော အယူအဆများကို ရိုးရှင်းပြီး နားလည်လွယ်စွာ ရှင်းပြခြင်း။"),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "အားနည်းချက်များ" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("အနည်းငယ် စူးစမ်းလိုစိတ် :D ...", ""),
                // ("လုပ်ဖော်ကိုင်ဖက်များကို အလွန်အကျွံယုံကြည်သည်၊ ...",
                //  "... တစ်ခါတစ်ရံ တစ်စုံတစ်ဦးက လက်ခံထားသောတာဝန်ကို မဖြည့်ဆည်းကြောင်း \
                //  အလွန်နောက်ကျမှသတိပြုမိပြီး ပြင်ဆင်ရန်ခက်ခဲသည်။ ၎င်းသည် အဖွဲ့စိတ်ဓာတ်ကိုလည်း \
                //  ပျက်စီးစေသည်။ ထို့ကြောင့် သေချာစွာစီစဉ်ခြင်း၊ peer review အားလုံးတွင်အသုံးပြုခြင်း၊ \
                //  ဘက်လိုက်မှုမရှိဘဲ အရည်အသွေးနှင့်တိကျမှုတောင်းဆိုခြင်းစသော \
                //  စီမံကိန်းစီမံခန့်ခွဲမှုကိရိယာများကို အသုံးပြုရန်ကြိုးစားပါသည်။"),
                // ("လုပ်ဖော်ကိုင်ဖက်များကို အလွန်အကျွံပံ့ပိုးသည်။",
                //  "အချို့က ၎င်းကိုအခွင့်ကောင်းယူတတ်ပြီး ကျွန်ုပ်ကိုမတည်ငြိမ်စေသည်။ မကောင်းပါ။ \
                //  ထိုအခြေအနေတွင် အထက်စီမံခန့်ခွဲမှု၏ပံ့ပိုးမှုနှင့်အကြံဉာဏ်ကို ရှာဖွေနိုင်ပြီး \
                //  လက်ခံနိုင်ကြောင်း သိပါသည်။ micromanagement ၏ကိရိယာများကို ရှောင်ရှားရန်ကြိုးစားပါသည်။"),
            ],
            _ => &[
                ("အနည်းငယ် စူးစမ်းလိုစိတ် :D ...", ""),
                // ("စစ်ဖိအားတွင်း အခြေခံသဘာဝမှာ ရပ်တန့်သွားခြင်း",
                //  "စစ်ဖိအားအမျိုးအစားသုံးမျိုးထဲမှ ကျွန်မသည် ရပ်တန့်သွားပြီး \
                //  ဖိအားပေးသည့်အခါ ကျိုးစားစွာ စဉ်းစားမရနိုင်သူဖြစ်သည်။ \
                //  ဤအရာကို ပြောင်းလဲရန် ကြိုးစားခဲ့ပြီး စစ်ဖိအားရှောင်ရန် \
                //  နည်းလမ်းများရှိပါသည် — အခြေခံကျကျ စီစဉ်ခြင်း၊ \
                //  TODO စာရင်း၊ လေ့ကျင့်ခန်းလုပ်ခြင်း၊ အနားယူချိန်များ၊ \
                //  လုပ်ငန်းနှင့် အစားအစာ၊ အနားယူချိန် — သို့သော် ဤအခြေခံများကို \
                //  တိကျကျလိုက်နာရမည်။ အခြေခံပျက်သွားလျှင် ကျန်းမာရေးကို \
                //  ပြန်လည်ရန် တစ်လခန့် လိုအပ်ပါသည်။"),
                // ("ရှက်ရွံ့ခြင်း၊ တစ်ခါတစ်ရံ ဒေါသထွက်ခြင်း၊ တစ်စုံတစ်ဦးက ရယ်မောလျှင်၊ ...",
                //  "... အထူးသဖြင့် အခြေအနေတွင် အားကိုးရာမဲ့ဖြစ်နေပြီး အရှက်ခွဲခံရသောအခါ။ \
                //  အမိုက်နှင့် မကောင်းသောစိတ်ရောနှောလာလျှင် အလွန်ဒေါသထွက်စေနိုင်သည်။ \
                //  အားကြီးသူက အားနည်းသူကို ဤသို့ပြုသောအခါလည်း ထိုနည်းတူခံစားရပြီး \
                //  ကျွန်ုပ်၏တုံ့ပြန်မှုကို မျိုချမည်မဟုတ် — ဝင်ရောက်ကြားဝင်ပါသည်။"),
                // ("တစ်စုံတစ်ဦးက ရယ်မောလျှင် ဒေါသထွက်သည်၊ ...",
                //  "... အထူးသဖြင့် အခြေအနေတွင် အားကိုးရာမဲ့ဖြစ်နေပြီး အရှက်ခွဲခံရသောအခါ။ \
                //  အမိုက်နှင့် မကောင်းသောစိတ်ရောနှောလာလျှင် အလွန်ဒေါသထွက်စေနိုင်သည်။ \
                //  အားကြီးသူက အားနည်းသူကို ဤသို့ပြုသောအခါလည်း ထိုနည်းတူခံစားရပြီး \
                //  ကျွန်ုပ်၏တုံ့ပြန်မှုကို မျိုချမည်မဟုတ် — ဝင်ရောက်ကြားဝင်ပါသည်။"),
                // ("အရည်အသွေးတွင် အကန့်အသတ်ဘယ်နေရာမှန်းမသိ။",
                //  "အလွန်အကျွံလုပ်မိသည်။ စီစဉ်ရန်၊ ဗားရှင်းများစွာပြုလုပ်ပြီး \
                //  အဆင့်လိုက်ဖွံ့ဖြိုးရန်ကြိုးစားသည် — ခြားနားချိန်များဖြင့်၊ \
                //  feedback ကို အလွန်လေးနက်စွာယူပြီး တစ်ခါတစ်ရံ \
                //  လွန်ကဲစွာလေးနက်သည် :D"),
                // ("လူတိုင်းသည် ကျွန်ုပ်သိသည့်အရာကို သိသည်ဟုထင်သည်။",
                //  "အရာများကို အလွန်မြန်စွာရှင်းပြရန်ကြိုးစားသည်။ အရှိန်ယူပြီး \
                //  အခြားသူက အချိန်မှီအချက်ပြမပေးလျှင် စကားစုကိုပြောင်းသွားသည်။ \
                //  လေ့ကျင့်ထားသော ညှိနှိုင်းသူဖြစ်သောကြောင့် ဤအရာကိုရှောင်ရှားရန် \
                //  ကြိုးစားသည်။ စိတ်ရှည်စွာနှေးကွေးနိုင်ပြီး လိုအပ်လျှင်ရပ်တန့်သည်။"),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "ဝါသနာများ" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(ကလေးဘဝကတည်းက ပုံဆွဲခြင်း၊ ပန်းချီဆွဲခြင်းနှင့် ပန်းပုထုခြင်းကို နှစ်သက်ခဲ့ပြီး ကျွန်ုပ်၏ ကလေးများကိုလည်း သင်ကြားပေးပါသည်)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("ဓာတ်ပုံရိုက်ခြင်း", "gettyimages"),
            ("Acrylic ပန်းချီ", "Miami"),
            ("မြေထည်ပြုလုပ်ခြင်း", "Budapest / London"),
            ("ခရီးသွား၊ တောင်တက်ခြင်း", ""),
            ("နက္ခတ္တဗေဒ", ""),
            ("ဥယျာဉ်စိုက်ပျိုးခြင်း", ""),
            ("ဟင်းချက်ပညာ", ""),
            ("အိမ်အလိုအလျောက်စနစ်", ""),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "ဤသည်မှာ PWA အက်ပ်ဖြစ်သည် — သင့်ဘရောက်ဇာမှ သင့်ဖုန်းပင်မစာမျက်နှာသို့ သိမ်းဆည်းနိုင်ပြီး မူရင်းအက်ပ်ကဲ့သို့ အသုံးပြုနိုင်ပါသည်"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "ဤ PDF ကို ဤဝဘ်အက်ပလီကေးရှင်းဖြင့် ဖန်တီးထားပါသည်။ (c) 2006 Finta István နှင့် GitHub copilot ပူးပေါင်းဆောင်ရွက်မှု။"
    }
}
