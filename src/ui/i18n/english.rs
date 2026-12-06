use super::UiI18n;

pub struct EnglishUi;

impl UiI18n for EnglishUi {
    fn tab_profile(&self) -> &'static str { "Profile" }
    fn tab_filter(&self) -> &'static str { "Filter" }
    fn tab_display(&self) -> &'static str { "Display" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "MSc Mechanical Engineer, Robotics & Informatics" }
    fn profile_title(&self) -> &'static str { "Software Engineer" }
    fn profile_location(&self) -> &'static str { "Austria" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Technical Skills" }
    fn section_countries(&self) -> &'static str { "Countries" }
    fn section_languages(&self) -> &'static str { "Language Skills" }
    fn section_companies(&self) -> &'static str { "Companies" }
    fn section_certificates(&self) -> &'static str { "Certificates" }
    fn filter_select_all(&self) -> &'static str { "Select all" }
    fn filter_clear_all(&self) -> &'static str { "Clear all" }

    fn section_job_roles(&self) -> &'static str { "Job Roles" }
    fn section_projects(&self) -> &'static str { "Projects" }
    fn section_tools(&self) -> &'static str { "Tools" }
    fn section_project_experience(&self) -> &'static str { "Project Experience" }

    fn section_main_chars(&self) -> &'static str { "My Main Characteristics" }
    fn role_achievements_title(&self) -> &'static str { "Key Achievements" }
    fn digital_skills_title(&self) -> &'static str { "Digital Skills" }
    fn digital_skills_text(&self) -> &'static str {
        "Comprehensive.\n\n\
         OS: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Developer tools, makefiles, compilers (C, C#, C++, some Rust, ...), interpreters \
         (Python, ...), text editors (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office and similar too), Browsers, Web \
         applications, Cloud providers (Vultr, Oracle, ...)\n\
         Graphics applications, OpenSCAD (3D designer), Eagle (circuit designer), Gimp, \
         screenshot tools, photo manipulation tools, ...\n\
         Basic AI knowledge, Advanced DLT (Distributed Ledger Technology) knowledge, \
         Stellar Network, smart contracts, ... Basic web development, HTML5, CSS, \
         JavaScript, some React, some NodeJS, ...\n\n\
         I quickly master applications, programming languages, and operating systems."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NET test development framework",
             "Later sold by Bosch to Vector."),
            ("SK24 lamp switch card synchronization",
             "Real-time synchronization of the traffic control lamp switch card's internal processes to the electrical grid's sine waves."),
            ("Vortexledger concept",
             "An open ledger and economy concept based on barter trade."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Select items on the Filter tab to see details here." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (embedded)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Server)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Cryptocurrencies / Open Ledger",
            "multimedia" => "Multimedia Programming",
            "system_design" => "System Design",
            "project_management" => "Project Management",
            "test_management" => "Test Management",
            "automated_testing" => "Automated Testing",
            "manual_testing" => "Manual Testing",
            "erp" => "ERP Systems",
            "administration" => "System Administration",
            "leading" => "Leadership",
            "auto_test_dev" => "Automated Test Development",
            // Countries
            "hungary" => "Hungary",
            "germany" => "Germany",
            "austria" => "Austria",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "Hungarian",
            "lang_german" => "German",
            "lang_english" => "English",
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
            "freelancer" => "Freelancer (2024–2025)",
            "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "University Diploma",
            "cert_pm" => "PM Certificate (PMCC)",
            "cert_sql" => "Database & SQL Fundamentals",
            "cert_js" => "JavaScript Certificate",
            "cert_ai" => "Programming with AI Agents",
            "cert_driving" => "Advanced Driving Technique",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQB Seminar",
            "cert_presentation" => "Presentation Techniques",
            "cert_access" => "MS Access 2003 (Intermediate)",
            "cert_canoe" => "CANoe Basics",
            "cert_dotnet" => ".NET, C# Course",
            "cert_moderation" => "Moderation – Basics",
            "cert_daf" => "German as a Foreign Language",
            "cert_germanistik" => "Internat. Summer Semester for German Studies",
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
            "wk_freelancer" => "Freelancer (2024–2025)",
            "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "Administrator",
            "jr_sw_dev" => "Software Developer, Architect",
            "jr_dept_head" => "Head of Department, System Architect",
            "jr_tester" => "Tester",
            "jr_test_mgr" => "Test Manager",
            "jr_test_dev" => "Test Developer",
            "jr_project_mgr" => "Project Manager",
            "jr_tutor" => "Private Tutor",
            "jr_idea_creator" => "Idea Creator",
            "jr_investor" => "Investor",
            "jr_trader" => "Trader",
            "jr_moderator" => "Moderator",
            // Projects (Sankey)
            "pj_labor" => "Laboratory",
            "pj_erp_system" => "ERP System",
            "pj_db_finance" => "Deutsche Bank Building Financing",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Anti-Money Laundering",
            "pj_junction" => "Junction Control Tool",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Medical Imaging",
            "pj_car_body" => "Car Body Computer",
            "pj_dcdc" => "DC/DC Converter",
            "pj_erp_bosch" => "ERP / Resource Planning",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Truck Body Computer",
            "pj_test_tools" => "Improvement of Test Tools",
            "pj_window_lifter" => "Window Lifter",
            "pj_contract" => "Contract (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Customer Cards",
            "pj_e_billing" => "Electronic Billing",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Mobile Car Takeover",
            "pj_supplier_inv" => "Supplier Invoice Control",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Open Ledger Tutoring (Hungarian)",
            "pj_ref2" => "Crypto Tutoring (English)",
            "pj_phase1_genesis" => "Bitcoin Genesis",
            "pj_phase2_altcoins" => "NXT, NEM & Horizon",
            "pj_phase3_iota" => "IOTA Founding Era",
            "pj_phase4_rwa" => "Curtly, Byteball & RWA",
            "pj_phase5_space" => "Vortexledger Genesis",
            "pj_phase6_stellar" => "Stellar Soroban & ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Administration",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embedded",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/server",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Multimedia Programming",
            "ex_system_design" => "System Design",
            "ex_project_mgmt" => "Project Management",
            "ex_leading" => "Leadership",
            "ex_manual_test" => "Manual Testing",
            "ex_auto_testing" => "Automated Testing",
            "ex_auto_test_dev" => "Automated Test Development",
            "ex_test_mgmt" => "Test Management",
            // Main Characteristics
            "mc_strengths" => "Strengths",
            "mc_weaknesses" => "Weaknesses",
            "mc_achievements" => "Key Achievements",
            "mc_countries" => "Countries",
            "mc_languages" => "Language Skills",
            "mc_certificates" => "Certificates",
            "mc_digital_skills" => "Digital Skills",
            "mc_hobbies" => "Hobbies",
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
            "tl_agilent" => "Agilent Instruments",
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
            "tl_digital_skills" => "Broad Digital Skills",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Microcontroller firmware for traffic systems & automotive ECUs",
            "c_win_gui" => "Windows desktop applications in C",
            "cpp_win_gui" => "Windows GUI applications in C++",
            "cpp_linux_server" => "Linux server-side development in C++",
            "csharp" => "C# (.NET) — test tools, ERP, Prüfloader",
            "sql" => "Database queries, stored procedures",
            "rust" => "Rust + Dioxus + WebAssembly for web apps",
            "cryptocurrencies" => "DLT, cryptocurrencies, Stellar Network, open ledger concepts",
            "multimedia" => "Multimedia & interactive presentations",
            "system_design" => "Architecture & system design for traffic control",
            "project_management" => "Leading teams and managing projects",
            "test_management" => "Test strategy, planning and reporting",
            "automated_testing" => "Automated HW/SW test development",
            "manual_testing" => "Functional & regression testing",
            "erp" => "Enterprise resource planning systems",
            "administration" => "System & network administration",
            "leading" => "Vilati — software development department leadership",
            "auto_test_dev" => "Bosch — automated test tool development",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Freelancer",
            "lang_hungarian" => "Native language",
            "lang_german" => "Was conversational, long unused",
            "lang_english" => "Basic conversation, technical literature, e-mail, chat",
            "mol" => "Laboratory system administration",
            "bako" => "ERP system administration",
            "teamcom" => "Financial multimedia software — Deutsche Bank, Citibank, C&L",
            "vilati" => "Traffic junction control, embedded C, department leadership",
            "mediso" => "Medical image processing",
            "bosch" => "Automotive ECU development & test — Body Computers, Window Lifters",
            "porsche" => "Dealer management systems — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — industrial test tool in C#",
            "bitnok" => "Blockchain project management — VortexLedger",
            "telekom" => "GIS / GeoRoute administration",
            "freelancer" => "Freelance reference works — superprof.hu, superprof.com",
            "vortexledger" => "Distributed Central Bank — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "University degree in engineering",
            "cert_pm" => "Project Management Certificate — PMCC",
            "cert_sql" => "Database and SQL fundamentals course",
            "cert_js" => "JavaScript development certificate",
            "cert_ai" => "Programming with AI agents course",
            "cert_driving" => "Advanced driving technique for safety",
            "cert_scrum" => "Scrum — PORSCHE internal course",
            "cert_istqb" => "ISTQB seminar — Bosch internal course",
            "cert_presentation" => "Presentation techniques — Develor course",
            "cert_access" => "MS Access 2003 (intermediate) — Controll Training",
            "cert_canoe" => "CANoe basics — VECTOR",
            "cert_dotnet" => ".NET, C# course — BME",
            "cert_moderation" => "Moderation – basics — Bosch internal",
            "cert_daf" => "German as a Foreign Language — Friedrich Schiller University Jena (TEMPUS scholarship)",
            "cert_germanistik" => "Internat. Summer Semester for German Studies — FSU Jena (International German Language Summer Camp)",
            // Workplace hints
            "wk_mol" => "Laboratory system administration",
            "wk_bako" => "ERP system administration",
            "wk_teamcom" => "Financial multimedia software — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Traffic junction control, embedded C, department leadership",
            "wk_mediso" => "Medical image processing",
            "wk_bosch" => "Automotive ECU development & test — Body Computers, Window Lifters",
            "wk_porsche" => "Dealer management systems — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — industrial test tool in C#",
            "wk_bitnok" => "Blockchain project management — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute administration",
            "wk_freelancer" => "Freelance reference works",
            "wk_vortexledger" => "Distributed Central Bank — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Truck Body Computer, test tools",
            "jr_test_dev" => "Bosch — Window Lifter, Truck Body Computer",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Freelancer — superprof.hu, superprof.com",
            "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            "pj_labor" => "MOL AG — laboratory system",
            "pj_erp_system" => "Bäko-Hungaria — enterprise resource planning",
            "pj_db_finance" => "Teamcom — Deutsche Bank building financing",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — multimedia editor",
            "pj_citibank" => "Teamcom — anti-money laundering",
            "pj_junction" => "Vilati — traffic junction control",
            "pj_btc5000" => "Vilati — traffic controller",
            "pj_sk24" => "Vilati — lamp switch card, real-time sync",
            "pj_ocit" => "Vilati — department leadership, OCIT standard",
            "pj_debrecen" => "Vilati — department leadership, Debrecen project",
            "pj_medical" => "Mediso — medical image processing",
            "pj_car_body" => "Bosch — car Body Computer, C embedded",
            "pj_dcdc" => "Bosch — DC/DC converter, C embedded",
            "pj_erp_bosch" => "Bosch — resource planning, C#",
            "pj_test_designer" => "Bosch — test designer tool, C#",
            "pj_test_net" => "Bosch — test development framework, C#",
            "pj_truck_body" => "Bosch — Truck Body Computer, test management",
            "pj_test_tools" => "Bosch — improvement of test tools",
            "pj_window_lifter" => "Bosch — window lifter, automated testing",
            "pj_contract" => "Porsche — contract management, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/server",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — customer cards, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — electronic billing, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/server",
            "pj_mobil_car" => "Porsche — mobile car takeover, C++ linux/server",
            "pj_supplier_inv" => "Porsche — supplier invoices, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — industrial test tool, C#",
            "pj_vortexledger" => "Bitnök — blockchain open ledger",
            "pj_georoute" => "Telekom — GIS/GeoRoute administration",
            "pj_ref1" => "Freelancer — Hungarian private tutor — https://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Freelancer — private tutoring in America — https://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
            "pj_phase1_genesis" => "Bitnök — Bitcoin discovery, Greencoin PoW critique, mining https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (Estonian blockchain notary experiment)",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation founding member, M2M payment, DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly short blockchain, Byteball EMERALD & CHARM RWA tokens",
            "pj_phase5_space" => "Vortexledger — Vortexledger concept, 3+D, NASA Titan, Venus life, Kuiper Belt",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, ZSOZSO utility token, CYBERFORINT distributed currency https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — Windows desktop applications",
            "ex_c_embedded" => "Vilati, Bosch — microcontroller firmware",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linux server",
            "ex_csharp" => "Bosch, Sigmatek — .NET applications",
            "ex_sql" => "Porsche — databases, stored procedures",
            "ex_multimedia" => "Teamcom — interactive financial presentations",
            "ex_system_design" => "Vilati — traffic control system design",
            "ex_project_mgmt" => "Vilati, Bitnök — project management",
            "ex_leading" => "Vilati — software development department leadership",
            "ex_manual_test" => "Bosch, Porsche — functional and regression testing",
            "ex_auto_testing" => "Bosch — automated HW/SW testing",
            "ex_auto_test_dev" => "Bosch — automated test tool development",
            "ex_test_mgmt" => "Bosch — test strategy, planning and reporting",
            // Main Characteristics hints
            "mc_strengths" => "Expertise, leadership and problem solving",
            "mc_weaknesses" => "Stress management and personal limits",
            "mc_achievements" => "Test.NET, SK24 synchronization, Vortexledger",
            "mc_countries" => "Hungary, Germany, Austria, Florida (US)",
            "mc_languages" => "Hungarian, German, English",
            "mc_certificates" => "Diploma, PM, SQL, JavaScript, AI, driving",
            "mc_digital_skills" => "Comprehensive digital skills",
            "mc_hobbies" => "Photography, painting, ceramics, travel and more",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — documentation, planning",
            "tl_clearcase" => "Bosch — version control",
            "tl_clearquest" => "Bosch — bug tracking",
            "tl_doors" => "Bosch — requirements management",
            "tl_isystem" => "Bosch — microcontroller debugging",
            "tl_dspace" => "Bosch — HiL testing",
            "tl_ni_teststand" => "Bosch — automated testing",
            "tl_ni_cvi" => "Bosch — semi-automatic testing",
            "tl_agilent" => "Bosch — instruments for window lifter test",
            "tl_opentest" => "Bosch — automated test tool (now Vector)",
            "tl_authors_dream" => "Teamcom — multimedia editor",
            "tl_authorware" => "Teamcom — Citibank multimedia",
            "tl_python" => "Bosch — TestDesigner scripts",
            "tl_snow" => "Telekom — ITSM ticketing",
            "tl_keil" => "Vilati — C167 microcontroller compiler",
            "tl_cosmic" => "Bosch — automotive microcontroller compiler",
            "tl_gnu_cc" => "Vilati — OCIT firmware under Linux",
            "tl_tornado" => "Vilati — VxWorks real-time development",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — industrial controller programming",
            "tl_node_js" => "Bitnök — open ledger tools",
            "tl_digital_skills" => "Bitnök, Vortexledger — broad digital skills across blockchain & economics",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "Generate PDF" }
    fn btn_export(&self) -> &'static str { "Export texts" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} From here on, checked items filter the content of the Display tab! If you change the company selection, the checkboxes below will be cleared automatically." }

    fn weaknesses_modal_text(&self) -> &'static str { "If you became curious to learn more about me, I look forward to an invitation so we can have a conversation. Many could take advantage of my weaknesses, so I prefer not to share them publicly. I know well how to cover and manage these weaknesses. I am a trained PM and moderator." }

    fn role_section_label(&self) -> &'static str { "Role" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Senior Open Ledger Architect",
            "szm" => "Software Engineer",
            "tm" => "Test Manager",
            "ca" => "Family Father",
            "mt" => "Private Tutor",
            "ic" => "Idea Creator / Muse",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Senior Open Ledger Architect",
            "szm" => "Software Engineer",
            "tm" => "Test Manager",
            "ca" => "Family Father",
            "mt" => "Private Tutor",
            "ic" => "Idea Creator / Muse",
            _ => "Software Engineer",
        }
    }
    fn role_target_title(&self) -> &'static str { "Target" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "As an experienced software engineer, since 2008 my goal has been to research \
                the causes of the economic crisis that emerged at that time and to try to build solutions \
                to counteract the processes that triggered the banking crisis. I studied economics books, \
                met with economists and investors. I also tried my hand at conventional stock exchanges \
                with varying success. In 2010 we moved with the family to Austria. PORSCHE honoured me \
                with a full-stack developer assignment. Alongside that, I discovered the open ledger \
                technology considered the foundation of a new economic model — I got to know Bitcoin. \
                I followed the emergence of this industry and participated in projects as well. I sensed \
                that this trend could be the basis for solving some well-known problems in economics, or \
                at least for improving them. Since then I have also been active in this industry, and I am \
                trying to develop new types of economies and payment instruments myself.",
            "szm" => "As an experienced software engineer with over a decade of industry \
                experience (especially in C, C#, C++, SQL, embedded systems), I want to \
                apply my knowledge and innovative problem-solving skills. \
                My goal is to contribute to my employer's economic success by developing \
                high-quality software solutions while continuously \
                expanding my expertise in new technologies.",
            "tm" => "With decades of software development background, I have extensive \
                test management experience in complex systems. My expertise covers \
                planning, managing and automating testing processes, as well as quality \
                assurance. I am proficient in manual and automated testing methodologies.",
            "ca" => "To save our planet for future generations, so they too can have the \
                opportunity to live successful lives and admire and explore nature and the \
                universes - our reality. I use every tool available for this, be it technological innovation, \
                political activism or community cooperation. It is important to convey \
                our values to my children.",
            "ic" => "Some consider me too sensitive, others too clever, because I am truly perceptive — \
                not only to my own problems and ideas, but also to those of others. When something captures \
                me this way, a thread starts running inside me, seeking the true root of the matter, and I \
                begin to observe the world through this thread involuntarily. Later, such an analysis usually \
                bears fruit, sometimes decades later. At university I learned methods that multiply these \
                abilities with techniques such as moderation, brainstorming, FMEA, ... and I have my own \
                techniques too. Sometimes I don't even notice, and I find a solution, note it down, discuss \
                it later with stakeholders and others, and learn from the feedback, which I take very \
                seriously — though sometimes I set it aside in favor of a smart compromise. Not only in my \
                work but also in my hobbies this is a great opportunity; I enjoy playing with the new, \
                sharing it with others — whether as open source development, an invention — and I am happy \
                when others can enjoy it too. I appreciate when people remember me, but sometimes I know \
                there is no other way; I accept it if they forget my name, because this already happened to \
                the inventor of the wheel — and that is precisely why everyone thinks of that person today, \
                not the possible later usurper of the patent. That could only be decisive for a while, but \
                in my case often because the thread running inside me produces new and better results. My \
                goals are such threads in my life, and because of them I can always find useful occupation.",
            "mt" => "I come from a family of teachers. My grandfather, István Finta, was entrusted with \
                the supervision of schools in Marosvásárhely (Târgu Mureș), and was a teacher in \
                Kisbárkány and Balatonakarattya — his memory is still preserved in Kisbárkány to this day. \
                My father, István László Finta, was a Master Goldsmith and also a teacher. He taught my \
                mother the art of goldsmithing, and sometimes he would sit me on his lap too, so I could \
                watch him work — I could even try soldering or operate the press machine as a small child. \
                Pottery and acrylic painting also became my hobbies thanks to the manual dexterity inherited \
                from my parents and passed on to my children. When I learned to read, I read my aunt Ági's \
                university notes on algorithms, enjoyed the possibilities hidden in algorithms, and this laid \
                the foundation for my later profession. I learned how important it is to pass on knowledge, \
                and also how to learn it in a motivated way. Before Florida, I decided to put my experience \
                and knowledge gained in the cryptocurrency field to use in teaching as well, to introduce \
                others to the wonderful and awe-inspiring mysteries of this world.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Strengths" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Product & Process Management",
                 "Experience in developing, supporting and optimizing various banking and automotive systems."),
                ("Analytical Thinking",
                 "Solving complex software and hardware-level programming tasks."),
                ("Precision & Attention to Detail",
                 "Meticulous work and accurate documentation."),
                ("Collaboration & Communication",
                 "Experience leading development teams and cooperating with cross-functional departments."),
                ("Agile Environment",
                 "Knowledge of digital channels and agile development environments."),
            ],
            "szm" => &[
                ("Software Development & Testing",
                 "Broad experience with C, C++, C# including real-time system synchronization and automated test framework development."),
                ("System-Level Thinking",
                 "Mechanical engineering background supporting hardware-level programming and understanding complex mechatronic systems."),
                ("Project Management & Leadership",
                 "Leading software development departments, system test coordination, Scrum and ISTQB methodologies."),
                ("Technological Diversity",
                 "Proficiency in Linux, Windows, SQL, web development and DLT concepts."),
                ("Problem Solving",
                 "Fast learner with excellent debugging and troubleshooting skills."),
            ],
            "tm" => &[
                ("Quality-Oriented Approach",
                 "Commitment to highest professional standards (ISTQB, Bosch internal standards)."),
                ("Proactive Problem Solving",
                 "Systematic and persistent root cause analysis, finding optimal solutions or compromises."),
                ("Prototypes & Frameworks",
                 "Designing and implementing internal test frameworks (e.g. Test.NET) for test automation."),
                ("Realistic Test Strategy",
                 "Aligning test environment validation with test result production timelines during planning."),
            ],
            "ca" => &[
                ("Perseverance",
                 "A persistent and determined approach to achieving goals."),
                ("Understanding towards others",
                 "Empathy and openness towards family and community members."),
                ("Deep humanity",
                 "Respect for human values and seeking harmonious coexistence."),
                ("Willingness to compromise and creativity",
                 "Flexible thinking and seeking creative solutions for everyday challenges."),
                ("Visual sense, spatial awareness, aesthetic sensitivity",
                 "Sensitivity to beauty and form, which is also reflected in hobby activities."),
            ],
            "mt" => &[
                ("Expertise in following cutting-edge technologies",
                 "My high school teacher (László Marx, son of the physicist György Marx) made me consciously \
                 aware of cutting-edge technologies. Since then I have consciously followed the evolution of \
                 computing. Already in 1983 I was teaching computer science at the Kaffka Margit gymnasium. \
                 Basic/Z80 machine code for the HT1080Z (the Hungarian equivalent of TRS80). I have been \
                 following the emerging Fintech industry since 2011. I then decided to follow and guide this \
                 topic as a named engineer, publishing mainly under the names ifinta and ifinta66."),
                ("Patience and empathy",
                 "Consideration of individual learning pace and personalized instruction."),
                ("Practical approach",
                 "Transferring applicable knowledge based on real project experience."),
                ("Communication skills",
                 "Explaining complex concepts in a simple and understandable way."),
            ],
            "ic" => &[
                ("Sensitivity, creativity and perseverance",
                 "I am perceptive to problems and ideas, I seek creative solutions and work persistently toward my goals."),
                ("Patience and empathy",
                 "I find ways to understand others' problems and ideas, and collaboratively — or on my own — the solution takes shape."),
                ("Engineering degree, toolset, practical approach",
                 "A mechanical engineering degree with deep electronics and IT expertise and broad tool knowledge enables me to find practical solutions to complex problems."),
                ("Communication skills",
                 "Approaching complex concepts in a simple and understandable way. Respecting the role of documentation, and knowledge of different cultures' documentation needs and mistakes, blending them for better solutions."),
                ("Familiarity with radical techniques and practical application",
                 "Sometimes a problem is easiest to outline clearly only after wiping the board clean. While someone is struggling with details, I also think of the Gordian knot."),
                ("Diverse cultural background, multiple perspectives, teamwork",
                 "Eastern cultures, Arts, Europe, USA — experiences from very different environments, which are indispensable for finding novelty. Respect for difference, based on thorough analysis of what came before. The new is always different. The question is only whether different means more, and why."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Weaknesses" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("A little curious :D ...", ""),
                // ("I trust colleagues too much, ...",
                //  "... sometimes I notice too late that someone is not fulfilling their committed task, and by then \
                //  it is hard to correct. This also ruins team spirit. That is why I try to use project management \
                //  tools such as thorough planning, applying peer review everywhere, and demanding quality and \
                //  accuracy without favoritism. My liberal, open-minded, prejudice-free, weakness-accepting nature \
                //  that is capable of finding appropriate compensation helps me in this."),
                // ("I support my colleagues too much.",
                //  "Some people tend to exploit this, and that throws me off balance. Not good. In such cases I know \
                //  to seek and accept the support and advice of upper management. I try to avoid the toolset of \
                //  micromanagement."),
            ],
            _ => &[
                ("A little curious :D ...", ""),
                // ("My basic nature under stress is to freeze",
                //  "Of the three stress types, I am the one who freezes and cannot even think properly \
                //  when pressured. I have tried to change this and have techniques to avoid stress, such as \
                //  thorough forward-looking planning, todo lists, relaxation exercises, breaks, a rhythmic \
                //  lifestyle, regular meals and rest — but these must be maintained precisely; the period \
                //  when this foundation may collapse should not exceed 2–3 days. If it does, it takes me \
                //  about a month to restore my health. Some people in my life have exploited this, so I \
                //  used to hide it, but in recent years I have started to change in this regard. I have not \
                //  become the diligent type; occasionally I allow myself to react verbally aggressively to \
                //  pressure, and that helps within a few minutes. I calm down, and I can quiet down and \
                //  think again."),
                // ("I get embarrassed, sometimes angry, when someone laughs at me, ...",
                //  "... especially when I am helpless in the situation, which may be humiliating. Stupidity paired with \
                //  malice can make me very angry. I feel the same when a stronger person does this to someone weaker, \
                //  but then I do not swallow my reaction — I intervene, sometimes recklessly, even against a power \
                //  advantage. It is not always right, but I can look in the mirror later."),
                // ("I get angry when someone laughs at me, ...",
                //  "... especially when I am helpless in the situation, which may be humiliating. Stupidity paired with \
                //  malice can make me very angry. I feel the same when a stronger person does this to someone weaker, \
                //  but then I do not swallow my reaction — I intervene, sometimes recklessly, even against a power \
                //  advantage. It is not always right, but I can look in the mirror later."),
                // ("I do not know where the limit is in quality.",
                //  "I push things too far. I try to plan, create multiple versions and develop in steps — with breaks, \
                //  and I take feedback very seriously, sometimes too much :D Sometimes I abandon something for years \
                //  because feedback discouraged me. I have many threads in my life, so I can also rationally insert \
                //  breaks and wait for the truly helpful feedback."),
                // ("I assume everyone knows what I know.",
                //  "I try to explain things too quickly. I speed up, and the other person loses the thread if they \
                //  do not signal in time. Since I am a trained moderator, I try to avoid this, but sometimes it can \
                //  happen that I move too fast — the learned techniques help me avoid it. I also ask back and obtain \
                //  the feedback needed to proceed. I can slow down patiently, choosing an approach the other person \
                //  understands. And I stop if necessary."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Hobbies" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Since childhood I have been fascinated by drawing, painting, and sculpture, and I teach these to my children as well)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Photography", "gettyimages"),
            ("Acrylic painting", "Miami"),
            ("Ceramics making", "Budapest / London"),
            ("Travel, hiking", ""),
            ("Astronomy", ""),
            ("Gardening", ""),
            ("Gastronomy", ""),
            ("Home automation", ""),
            ("Whistling", "I learned to whistle in the last few years. I do it sometimes. Sorry about that."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "This is a PWA App — you can save it from your browser to your phone\u{2019}s home screen as if it were a native app"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "This PDF was created with this web application. (c) 2006 Finta István and GitHub copilot cowork."
    }
}
