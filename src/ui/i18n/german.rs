use super::UiI18n;

pub struct GermanUi;

impl UiI18n for GermanUi {
    fn tab_profile(&self) -> &'static str { "Profil" }
    fn tab_filter(&self) -> &'static str { "Filter" }
    fn tab_display(&self) -> &'static str { "Anzeige" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "Dipl.-Ing. Maschinenbau, Robotik-Informatik" }
    fn profile_title(&self) -> &'static str { "Software-Entwickler" }
    fn profile_location(&self) -> &'static str { "Österreich" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Technische Kenntnisse" }
    fn section_countries(&self) -> &'static str { "Länder" }
    fn section_languages(&self) -> &'static str { "Sprachkenntnisse" }
    fn section_companies(&self) -> &'static str { "Firmen" }
    fn section_certificates(&self) -> &'static str { "Zertifikate" }
    fn filter_select_all(&self) -> &'static str { "Alle auswählen" }
    fn filter_clear_all(&self) -> &'static str { "Alle löschen" }

    fn section_job_roles(&self) -> &'static str { "Positionen" }
    fn section_projects(&self) -> &'static str { "Projekte" }
    fn section_tools(&self) -> &'static str { "Werkzeuge" }
    fn section_project_experience(&self) -> &'static str { "Projekte – detailliert" }

    fn section_main_chars(&self) -> &'static str { "Meine Hauptmerkmale" }
    fn role_achievements_title(&self) -> &'static str { "Wichtigste Erfolge" }
    fn digital_skills_title(&self) -> &'static str { "Digitale Kompetenzen" }
    fn digital_skills_text(&self) -> &'static str {
        "Umfassend.\n\n\
         OS: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Developer tools, Makefiles, Compiler (C, C#, C++, etwas Rust, ...), Interpreter \
         (Python, ...), Texteditoren (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office und ähnliche ebenfalls), Browser, Web-\
         Anwendungen, Cloud-Provider (Vultr, Oracle, ...)\n\
         Grafikanwendungen, OpenSCAD (3D-Designer), Eagle (Schaltungsdesigner), Gimp, \
         Screenshot-Tools, Fotobearbeitungsprogramme, ...\n\
         Grundlegende KI-Kenntnisse, Fortgeschrittene DLT (Distributed Ledger Technology)--\
         Kenntnisse, Stellar Network, Smart Contracts, ... Grundlegende Webentwicklung, HTML5, \
         CSS, JavaScript, etwas React, etwas NodeJS, ...\n\n\
         Ich eigne mir schnell Anwendungen, Programmiersprachen und Betriebssysteme an."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NET Testentwicklungs-Framework",
             "Später von Bosch an Vector verkauft."),
            ("SK24 Lampenschaltkarte Synchronisation",
             "Echtzeit-Synchronisation der internen Prozesse der Verkehrssteuerungs-Lampenschaltkarte mit den Sinuswellen des Stromnetzes."),
            ("Vortexledger-Konzept",
             "Ein auf Tauschhandel basierendes Open-Ledger- und Wirtschaftskonzept."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Wählen Sie Elemente im Filter-Tab aus, um Details hier zu sehen." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "C (embedded)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Server)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Kryptowährungen / Open Ledger",
            "multimedia" => "Multimedia-Programmierung",
            "system_design" => "System-Design",
            "project_management" => "Projektmanagement",
            "test_management" => "Test Management",
            "automated_testing" => "Automatisiertes Testen",
            "manual_testing" => "Manuelles Testen",
            "erp" => "ERP-Systeme",
            "administration" => "Systemadministration",
            "leading" => "Leitung",
            "auto_test_dev" => "Automatisierte-Test Entwicklung",
            "hungary" => "Ungarn",
            "germany" => "Deutschland",
            "austria" => "Österreich",
            "usa" => "Florida, US",
            "lang_hungarian" => "Ungarisch",
            "lang_german" => "Deutsch",
            "lang_english" => "Englisch",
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
            "cert_diploma" => "Universitätsdiplom",
            "cert_pm" => "PM-Zertifikat (PMCC)",
            "cert_sql" => "Datenbank & SQL Grundlagen",
            "cert_js" => "JavaScript-Zertifikat",
            "cert_ai" => "Programmierung mit KI-Agenten",
            "cert_driving" => "Fahrtechnik-Zertifikat",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQB-Seminar",
            "cert_presentation" => "Präsentationstechniken",
            "cert_access" => "MS Access 2003 (Mittelstufe)",
            "cert_canoe" => "CANoe Grundlagen",
            "cert_dotnet" => ".NET, C# Kurs",
            "cert_moderation" => "Moderation – Grundlagen",
            "cert_daf" => "Deutsch als Fremdsprache",
            "cert_germanistik" => "Internat. Sommersemester für Germanistik",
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
            "jr_sw_dev" => "Software-Entwickler, Architekt",
            "jr_dept_head" => "Abteilungsleiter, Systemarchitekt",
            "jr_tester" => "Tester",
            "jr_test_mgr" => "Test-Manager",
            "jr_test_dev" => "Test-Entwickler",
            "jr_project_mgr" => "Projekt Manager",
            "jr_tutor" => "Privatlehrer",
            "jr_idea_creator" => "Ideengeber",
            "jr_investor" => "Investor",
            "jr_trader" => "Trader",
            "jr_moderator" => "Moderator",
            // Projects (Sankey)
            "pj_labor" => "Labor",
            "pj_erp_system" => "ERP-System",
            "pj_db_finance" => "Deutsche Bank Baufinanzierung",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Abwehr von Geldwäsche",
            "pj_junction" => "Prüftool",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Bildverarbeitung",
            "pj_car_body" => "PKW Body Computer",
            "pj_dcdc" => "DC/DC Wandler",
            "pj_erp_bosch" => "Wirtschaftsplanung",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "LKW Body Computer",
            "pj_test_tools" => "Verbesserung Test Tools",
            "pj_window_lifter" => "Fensterheber",
            "pj_contract" => "Auftrag",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Kunden-Karten",
            "pj_e_billing" => "Elektronisches Rechnunglegung",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Mobile-Fahrzeugannahme",
            "pj_supplier_inv" => "Eingangsrechnungkontrolle",
            "pj_prufloader" => "Prüfloader",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Open-Ledger-Unterricht (Ungarisch)",
            "pj_ref2" => "Krypto-Unterricht (Englisch)",
            "pj_phase1_genesis" => "Bitcoin Genesis",
            "pj_phase2_altcoins" => "NXT, NEM & Horizon",
            "pj_phase3_iota" => "IOTA-Gründungsära",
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
            "ex_multimedia" => "Multimedia-Programmierung",
            "ex_system_design" => "System-Design",
            "ex_project_mgmt" => "Projektmanagement",
            "ex_leading" => "Leitung",
            "ex_manual_test" => "Manuelles Testen",
            "ex_auto_testing" => "Automatisiertes Testen",
            "ex_auto_test_dev" => "Automatisierte-Test Entwicklung",
            "ex_test_mgmt" => "Test Management",
            // Main Characteristics
            "mc_strengths" => "Stärken",
            "mc_weaknesses" => "Schwächen",
            "mc_achievements" => "Wichtigste Erfolge",
            "mc_countries" => "Länder",
            "mc_languages" => "Sprachkenntnisse",
            "mc_certificates" => "Zertifikate",
            "mc_digital_skills" => "Digitale Kompetenzen",
            "mc_hobbies" => "Hobbys",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM Debugger",
            "tl_dspace" => "dSPACE Testturm",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Agilent Messgeräte",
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
            "tl_digital_skills" => "Umfassende digitale Kenntnisse",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Mikrocontroller-Firmware für Verkehrssysteme & Automotive-ECUs",
            "c_win_gui" => "Windows-Desktop-Anwendungen in C",
            "cpp_win_gui" => "Windows-GUI-Anwendungen in C++",
            "cpp_linux_server" => "Linux-Server-Entwicklung in C++",
            "csharp" => "C# (.NET) — Testtools, ERP, Prüfloader",
            "sql" => "Datenbankabfragen, gespeicherte Prozeduren",
            "rust" => "Rust + Dioxus + WebAssembly für Webanwendungen",
            "cryptocurrencies" => "DLT, Kryptowährungen, Stellar Network, Open-Ledger-Konzepte",
            "multimedia" => "Multimedia & interaktive Präsentationen",
            "system_design" => "Architektur & Systemdesign für Verkehrssteuerung",
            "project_management" => "Teamführung und Projektmanagement",
            "test_management" => "Teststrategie, Planung und Berichterstattung",
            "automated_testing" => "Automatisierte HW/SW-Testentwicklung",
            "manual_testing" => "Funktionale Tests & Regressionstests",
            "erp" => "Unternehmensressourcenplanung",
            "administration" => "System- und Netzwerkadministration",
            "leading" => "Vilati — Abteilungsleitung Softwareentwicklung",
            "auto_test_dev" => "Bosch — automatisierte Testtool-Entwicklung",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Freelancer",
            "lang_hungarian" => "Muttersprache",
            "lang_german" => "Verhandlungssicher gewesen, lange nicht benutzt",
            "lang_english" => "Grundkonversation, Fachliteratur, E-Mail, Chat",
            "mol" => "Administration des Laborsystems",
            "bako" => "ERP-Systemadministration",
            "teamcom" => "Finanzmultimedia-Software — Deutsche Bank, Citibank, C&L",
            "vilati" => "Verkehrssteuerung, eingebettetes C, Abteilungsleitung",
            "mediso" => "Medizinische Bildverarbeitung",
            "bosch" => "Automotive-ECU-Entwicklung & Test — Body Computer, Fensterheber",
            "porsche" => "Händlermanagement-Systeme — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — industrielles Testtool in C#",
            "bitnok" => "Blockchain-Projektmanagement — VortexLedger",
            "telekom" => "GIS / GeoRoute Administration",
            "freelancer" => "Freiberufliche Referenzarbeiten — superprof.hu, superprof.com",
            "vortexledger" => "Verteilte Zentralbank — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Ingenieurstudium-Abschluss",
            "cert_pm" => "Projektmanagement-Zertifikat — PMCC",
            "cert_sql" => "Datenbank- und SQL-Grundlagenkurs",
            "cert_js" => "JavaScript-Entwicklungszertifikat",
            "cert_ai" => "Programmierung mit KI-Agenten Kurs",
            "cert_driving" => "Fahrtechnik für Sicherheit",
            "cert_scrum" => "Scrum — PORSCHE-interner Kurs",
            "cert_istqb" => "ISTQB-Seminar — Bosch-interner Kurs",
            "cert_presentation" => "Präsentationstechniken — Develor Kurs",
            "cert_access" => "MS Access 2003 (Mittelstufe) — Controll Training",
            "cert_canoe" => "CANoe Grundlagen — VECTOR",
            "cert_dotnet" => ".NET, C# Kurs — BME",
            "cert_moderation" => "Moderation – Grundlagen — Bosch-intern",
            "cert_daf" => "Deutsch als Fremdsprache — Friedrich Schiller Universität Jena (TEMPUS-Stipendium)",
            "cert_germanistik" => "Internat. Sommersemester für Germanistik — FSU Jena (Internationales Sommer-Sprachcamp)",
            // Workplace hints
            "wk_mol" => "Administration des Laborsystems",
            "wk_bako" => "ERP-Systemadministration",
            "wk_teamcom" => "Finanzmultimedia-Software — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Verkehrssteuerung, eingebettetes C, Abteilungsleitung",
            "wk_mediso" => "Medizinische Bildverarbeitung",
            "wk_bosch" => "Automotive-ECU-Entwicklung & Test — Body Computer, Fensterheber",
            "wk_porsche" => "Händlermanagement-Systeme — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — industrielles Testtool in C#",
            "wk_bitnok" => "Blockchain-Projektmanagement — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute Administration",
            "wk_freelancer" => "Freiberufliche Referenzarbeiten",
            "wk_vortexledger" => "Verteilte Zentralbank — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — LKW Body Computer, Test Tools",
            "jr_test_dev" => "Bosch — Fensterheber, LKW Body Computer",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Freelancer — superprof.hu, superprof.com",
            "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            "pj_labor" => "MOL AG — Laborsystem",
            "pj_erp_system" => "Bäko-Hungaria — Unternehmensressourcenplanung",
            "pj_db_finance" => "Teamcom — Deutsche Bank Baufinanzierung",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — Multimedia-Editor",
            "pj_citibank" => "Teamcom — Abwehr von Geldwäsche",
            "pj_junction" => "Vilati — Verkehrssteuerung",
            "pj_btc5000" => "Vilati — Verkehrssteuerung",
            "pj_sk24" => "Vilati — Lampenschaltkarte, Echtzeitsynchronisation",
            "pj_ocit" => "Vilati — Abteilungsleitung, OCIT-Standard",
            "pj_debrecen" => "Vilati — Abteilungsleitung, Debrecen-Projekt",
            "pj_medical" => "Mediso — Medizinische Bildverarbeitung",
            "pj_car_body" => "Bosch — PKW Body Computer, C embedded",
            "pj_dcdc" => "Bosch — DC/DC Wandler, C embedded",
            "pj_erp_bosch" => "Bosch — Wirtschaftsplanung, C#",
            "pj_test_designer" => "Bosch — Testdesigner-Tool, C#",
            "pj_test_net" => "Bosch — Testentwicklungs-Framework, C#",
            "pj_truck_body" => "Bosch — LKW Body Computer, Testmanagement",
            "pj_test_tools" => "Bosch — Verbesserung der Testtools",
            "pj_window_lifter" => "Bosch — Fensterheber, automatisiertes Testen",
            "pj_contract" => "Porsche — Auftragsmanagement, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/server",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — Kunden-Karten, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — Elektronische Rechnunglegung, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/server",
            "pj_mobil_car" => "Porsche — Mobile-Fahrzeugannahme, C++ linux/server",
            "pj_supplier_inv" => "Porsche — Eingangsrechnungkontrolle, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — industrielles Testtool, C#",
            "pj_vortexledger" => "Bitnök — Blockchain Open Ledger",
            "pj_georoute" => "Telekom — GIS/GeoRoute Administration",
            "pj_ref1" => "Freelancer — ungarischer Privatlehrer — https://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Freelancer — Privatlehrer in Amerika — https://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
            "pj_phase1_genesis" => "Bitnök — Bitcoin-Entdeckung, Greencoin PoW-Kritik, Mining https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (estnisches Blockchain-Notar-Experiment)",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation Gründungsmitglied, M2M-Zahlung, DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly kurze Blockchain, Byteball EMERALD & CHARM RWA-Token",
            "pj_phase5_space" => "Vortexledger — Vortexledger-Konzept, 3+D, NASA Titan, Venus-Leben, Kuiper-Gürtel",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, ZSOZSO Utility-Token, CYBERFORINT verteilte Währung https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — Windows-Desktop-Anwendungen",
            "ex_c_embedded" => "Vilati, Bosch — Mikrocontroller-Firmware",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linux Server",
            "ex_csharp" => "Bosch, Sigmatek — .NET Anwendungen",
            "ex_sql" => "Porsche — Datenbanken, gespeicherte Prozeduren",
            "ex_multimedia" => "Teamcom — interaktive Finanzpräsentationen",
            "ex_system_design" => "Vilati — Verkehrssteuerung Systemdesign",
            "ex_project_mgmt" => "Vilati, Bitnök — Projektmanagement",
            "ex_leading" => "Vilati — Abteilungsleitung Softwareentwicklung",
            "ex_manual_test" => "Bosch, Porsche — funktionale Tests, Regressionstests",
            "ex_auto_testing" => "Bosch — automatisiertes HW/SW-Testen",
            "ex_auto_test_dev" => "Bosch — automatisierte Testtool-Entwicklung",
            "ex_test_mgmt" => "Bosch — Teststrategie, Planung, Berichterstattung",
            // Main Characteristics hints
            "mc_strengths" => "Fachkompetenz, Führung und Problemlösung",
            "mc_weaknesses" => "Stressbewältigung und persönliche Grenzen",
            "mc_achievements" => "Test.NET, SK24 Synchronisation, Vortexledger",
            "mc_countries" => "Ungarn, Deutschland, Österreich, Florida (US)",
            "mc_languages" => "Ungarisch, Deutsch, Englisch",
            "mc_certificates" => "Diplom, PM, SQL, JavaScript, KI, Fahrtechnik",
            "mc_digital_skills" => "Umfassende digitale Kompetenzen",
            "mc_hobbies" => "Fotografie, Malerei, Keramik, Reisen und mehr",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — Dokumentation, Planung",
            "tl_clearcase" => "Bosch — Versionskontrolle",
            "tl_clearquest" => "Bosch — Fehlerverfolgung",
            "tl_doors" => "Bosch — Anforderungsmanagement",
            "tl_isystem" => "Bosch — Mikrocontroller-Debugging",
            "tl_dspace" => "Bosch — HiL-Testen",
            "tl_ni_teststand" => "Bosch — automatisiertes Testen",
            "tl_ni_cvi" => "Bosch — halbautomatisches Testen",
            "tl_agilent" => "Bosch — Messgeräte für Fensterheber-Test",
            "tl_opentest" => "Bosch — automatisiertes Testtool (jetzt Vector)",
            "tl_authors_dream" => "Teamcom — Multimedia-Editor",
            "tl_authorware" => "Teamcom — Citibank Multimedia",
            "tl_python" => "Bosch — TestDesigner-Skripte",
            "tl_snow" => "Telekom — ITSM-Ticketing",
            "tl_keil" => "Vilati — C167 Mikrocontroller-Compiler",
            "tl_cosmic" => "Bosch — Automotive Mikrocontroller-Compiler",
            "tl_gnu_cc" => "Vilati — OCIT-Firmware unter Linux",
            "tl_tornado" => "Vilati — VxWorks Echtzeit-Entwicklung",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — industrielle Steuerungsprogrammierung",
            "tl_node_js" => "Bitnök — Open-Ledger-Tools",
            "tl_digital_skills" => "Bitnök, Vortexledger — umfassende digitale Kenntnisse in Blockchain & Wirtschaft",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "PDF erstellen" }
    fn btn_export(&self) -> &'static str { "Texte exportieren" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} Ab hier filtern die ausgewählten Einträge den Inhalt der Anzeige-Seite! Wenn Sie die Firmenauswahl ändern, werden die untenstehenden Kontrollkästchen automatisch zurückgesetzt." }

    fn weaknesses_modal_text(&self) -> &'static str { "Wenn Sie neugierig geworden sind und mehr über mich erfahren möchten, freue ich mich über eine Einladung zu einem Gespräch. Viele könnten meine Schwächen ausnutzen, deshalb teile ich sie lieber nicht öffentlich. Ich kann diese Schwächen gut abdecken und handhaben. Ich bin ausgebildeter PM und Moderator." }

    fn role_section_label(&self) -> &'static str { "Rolle" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Senior Open Ledger Architekt",
            "szm" => "Software-Entwickler",
            "tm" => "Testmanager",
            "ca" => "Familienvater",
            "mt" => "Privatlehrer",
            "ic" => "Ideengeber / Muse",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Senior Open Ledger Architekt",
            "szm" => "Software-Entwickler",
            "tm" => "Testmanager",
            "ca" => "Familienvater",
            "mt" => "Privatlehrer",
            "ic" => "Ideengeber / Muse",
            _ => "Software-Entwickler",
        }
    }
    fn role_target_title(&self) -> &'static str { "Zielsetzung" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "Als erfahrener Software-Entwickler ist es seit 2008 mein Ziel, die Ursachen \
                der damals entstandenen Wirtschaftskrise zu erforschen und L\u{00f6}sungen zu entwickeln, \
                um den die Bankenkrise ausl\u{00f6}senden Prozessen entgegenzuwirken. Ich studierte \
                volkswirtschaftliche B\u{00fc}cher, traf mich mit \u{00d6}konomen und Investoren. Ich versuchte \
                mich auch an den \u{00fc}blichen B\u{00f6}rsen mit mehr oder weniger Erfolg. 2010 zogen wir mit \
                der Familie nach \u{00d6}sterreich. PORSCHE beehrte mich mit einer Full-Stack-Entwickleraufgabe. \
                Daneben entdeckte ich die als Grundlage eines neuen Wirtschaftsmodells geltende \
                Open-Ledger-Technologie — ich lernte Bitcoin kennen. Ich verfolgte die Entfaltung \
                dieser Branche und nahm auch an Projekten teil. Ich ahnte, dass dieser Trend die \
                Grundlage f\u{00fc}r die L\u{00f6}sung einiger bekannter Probleme der Volkswirtschaftslehre sein \
                k\u{00f6}nnte, zumindest f\u{00fc}r deren Verbesserung. Seitdem bin ich auch in dieser Branche \
                t\u{00e4}tig und versuche selbst neue Arten von Wirtschaftssystemen und Zahlungsmitteln \
                zu entwickeln.",
            "szm" => "Als erfahrener Software-Entwickler mit über einem Jahrzehnt \
                Branchenerfahrung (insbesondere C, C#, C++, SQL, eingebettete Systeme) \
                möchte ich mein Wissen und meine innovativen Problemlösungsfähigkeiten \
                einsetzen. Mein Ziel ist es, durch die Entwicklung hochwertiger \
                Softwarelösungen zum wirtschaftlichen Erfolg meines Arbeitgebers beizutragen.",
            "tm" => "Mit jahrzehntelanger Softwareentwicklungserfahrung verfüge ich über \
                umfangreiche Testmanagement-Erfahrung in komplexen Systemen. Meine \
                Expertise umfasst die Planung, Verwaltung und Automatisierung von \
                Testprozessen sowie die Qualitätssicherung. Ich bin versiert in manuellen \
                und automatisierten Testmethoden.",
            "ca" => "Unseren Planeten für zukünftige Generationen retten, damit auch sie \
                die Möglichkeit haben, ein erfolgreiches Leben zu führen und die Natur \
                und die Universen - unsere Realität - zu bewundern und zu entdecken. Dafür setze ich alle \
                verfügbaren Mittel ein, sei es technologische Innovation, politischer \
                Aktivismus oder gemeinschaftliches Engagement. Es ist wichtig, unsere \
                Werte an meine Kinder weiterzugeben.",
            "ic" => "Manche halten mich für zu sensibel, andere für zu klug, denn ich bin wirklich \
                feinfühlig — nicht nur für meine eigenen Probleme und Ideen, sondern auch für die anderer. \
                Wenn mich etwas so berührt, beginnt in mir ein Faden zu laufen, der die wahre Ursache sucht, \
                und ich beginne unwillkürlich, die Welt auch durch diesen Faden zu betrachten. Später bringt \
                eine solche Analyse meist Ergebnisse, manchmal Jahrzehnte später. An der Universität lernte \
                ich Methoden, die diese Fähigkeiten mit Techniken wie Moderation, Brainstorming, FMEA usw. \
                vervielfachen — und ich habe auch eigene Techniken. Manchmal bemerke ich es gar nicht und \
                finde eine Lösung, notiere sie, bespreche sie später mit Beteiligten und lerne aus dem \
                Feedback, das ich sehr ernst nehme — manchmal aber auch im Sinne eines klugen Kompromisses \
                eliminiere. Nicht nur in meiner Arbeit, sondern auch in meinen Hobbys ist dies eine große \
                Chance; ich spiele gerne mit dem Neuen, teile es mit anderen — ob als Open-Source-Entwicklung \
                oder Erfindung — und bin glücklich, wenn andere es auch genießen können.",
            "mt" => "Ich stamme aus einer Lehrerfamilie. Mein Großvater, István Finta, war in \
                Marosvásárhely (Târgu Mureș) mit der Schulaufsicht betraut und lehrte in Kisbárkány \
                und Balatonakarattya — sein Andenken wird in Kisbárkány bis heute bewahrt. Mein Vater, \
                István László Finta, war Goldschmiedemeister und ebenfalls Lehrer. Er lehrte meine \
                Mutter die Goldschmiedekunst, und auch mich setzte er manchmal auf seinen Schoß, damit \
                ich seine Arbeit beobachten konnte — ich durfte sogar löten oder die Pressmaschine \
                bedienen, schon als kleines Kind. Töpferei und Acrylmalerei wurden dank der von meinen \
                Eltern geerbten und an meine Kinder weitergegebenen Geschicklichkeit zu meinen Hobbys. \
                Als ich lesen lernte, las ich die Universitätsnotizen meiner Tante Ági über Algorithmen, \
                genoss die in Algorithmen verborgenen Möglichkeiten, und dies legte den Grundstein für \
                meinen späteren Beruf. Ich lernte, wie wichtig es ist, Wissen weiterzugeben, und auch, \
                wie man es motiviert erlernen kann. Vor Florida beschloss ich, meine im Bereich der \
                Kryptowährungen gesammelten Erfahrungen und mein Wissen auch im Unterricht einzusetzen, \
                um andere in die wunderbaren und ehrfurchtgebietenden Geheimnisse dieser Welt einzuführen.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Stärken" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Produkt- & Prozessmanagement",
                 "Erfahrung in der Entwicklung, Unterstützung und Optimierung verschiedener Bank- und Automobilsysteme."),
                ("Analytisches Denken",
                 "Lösung komplexer Software- und hardwarenaher Programmieraufgaben."),
                ("Präzision & Detailgenauigkeit",
                 "Sorgfältige Arbeit und genaue Dokumentation."),
                ("Zusammenarbeit & Kommunikation",
                 "Erfahrung in der Leitung von Entwicklerteams und Zusammenarbeit mit Fachabteilungen."),
                ("Agile Umgebung",
                 "Kenntnisse digitaler Kanäle und agiler Entwicklungsumgebungen."),
            ],
            "szm" => &[
                ("Softwareentwicklung & Testen",
                 "Breite Erfahrung mit C, C++, C# einschließlich Echtzeit-Systemsynchronisation und automatisierter Testframework-Entwicklung."),
                ("Systemdenken",
                 "Maschinenbau-Hintergrund, der hardwarenahe Programmierung und das Verständnis komplexer mechatronischer Systeme unterstützt."),
                ("Projektmanagement & Führung",
                 "Leitung von Softwareentwicklungsabteilungen, Systemtest-Koordination, Scrum- und ISTQB-Methoden."),
                ("Technologische Vielfalt",
                 "Kenntnisse in Linux, Windows, SQL, Webentwicklung und DLT-Konzepten."),
                ("Problemlösung",
                 "Schnelle Auffassungsgabe mit ausgezeichneten Debugging- und Fehlerbehebungsfähigkeiten."),
            ],
            "tm" => &[
                ("Qualitätsorientierter Ansatz",
                 "Verpflichtung zu höchsten Fachstandards (ISTQB, Bosch-interne Standards)."),
                ("Proaktive Problemlösung",
                 "Systematische und beharrliche Ursachenanalyse, Finden optimaler Lösungen oder Kompromisse."),
                ("Prototypen & Frameworks",
                 "Entwurf und Implementierung interner Test-Frameworks (z.B. Test.NET) für die Testautomatisierung."),
                ("Realistische Teststrategie",
                 "Abstimmung der Testumgebungsvalidierung mit der Testergebnisproduktion bei der Planung."),
            ],
            "ca" => &[
                ("Ausdauer",
                 "Ein beharrlicher und zielstrebiger Ansatz zur Erreichung von Zielen."),
                ("Verständnis gegenüber anderen",
                 "Empathie und Offenheit gegenüber Familien- und Gemeindemitgliedern."),
                ("Tiefe Menschlichkeit",
                 "Respekt vor menschlichen Werten und Suche nach harmonischem Zusammenleben."),
                ("Kompromissbereitschaft und Kreativität",
                 "Flexibles Denken und Suche nach kreativen Lösungen für alltägliche Herausforderungen."),
                ("Visualität, Raumgefühl, ästhetisches Empfinden",
                 "Sensibilität für Schönheit und Form, die sich auch in Hobbyaktivitäten widerspiegelt."),
            ],
            "mt" => &[
                ("Erfahrung im Verfolgen von Spitzentechnologien",
                 "Mein Gymnasiallehrer (László Marx, Sohn des Physikers György Marx) lenkte meine \
                 Aufmerksamkeit bewusst auf Spitzentechnologien. Seitdem verfolge ich die Entwicklung der \
                 Informatik bewusst. Bereits 1983 unterrichtete ich Informatik am Kaffka-Margit-Gymnasium. \
                 Basic/Z80-Maschinencode für den HT1080Z (das ungarische Pendant zum TRS80). Seit 2011 \
                 verfolge ich die aufkommende Fintech-Branche. Damals entschied ich, dieses Thema als \
                 namentlich bekannter Ingenieur zu verfolgen und zu leiten, und publizierte hauptsächlich \
                 unter den Namen ifinta und ifinta66."),
                ("Geduld und Empathie",
                 "Berücksichtigung des individuellen Lerntempos und personalisierter Unterricht."),
                ("Praxisorientierter Ansatz",
                 "Vermittlung anwendbaren Wissens basierend auf realer Projekterfahrung."),
                ("Kommunikationsfähigkeit",
                 "Erklärung komplexer Konzepte auf einfache und verständliche Weise."),
            ],
            "ic" => &[
                ("Sensibilität, Kreativität und Ausdauer",
                 "Ich bin feinfühlig für Probleme und Ideen, suche kreative Lösungen und arbeite beharrlich an meinen Zielen."),
                ("Geduld und Empathie",
                 "Ich finde Wege, die Probleme und Ideen anderer zu verstehen, und gemeinsam — oder auch allein — entsteht die Lösung."),
                ("Ingenieurabschluss, Werkzeugpalette, praxisorientierter Ansatz",
                 "Ein Maschinenbau-Abschluss mit tiefgreifendem Elektronik- und IT-Know-how und breitem Werkzeugwissen ermöglicht es mir, praktische Lösungen für komplexe Probleme zu finden."),
                ("Kommunikationsfähigkeit",
                 "Komplexe Konzepte einfach und verständlich aufbereiten. Respekt vor der Rolle der Dokumentation und Kenntnis unterschiedlicher kultureller Dokumentationsbedarfe und -fehler, deren Verschmelzung zu besseren Lösungen."),
                ("Kenntnis radikaler Techniken und praktische Anwendung",
                 "Manchmal lässt sich ein Problem am einfachsten erst nach dem Abwischen der Tafel verständlich skizzieren. Während andere sich mit Details herumschlagen, denke ich auch an den Gordischen Knoten."),
                ("Vielfältiger kultureller Hintergrund, viele Perspektiven, Teamarbeit",
                 "Östliche Kulturen, Künste, Europa, USA — Erfahrungen aus sehr unterschiedlichen Umgebungen, die für das Finden von Neuem unverzichtbar sind. Respekt für das Anderssein, basierend auf gründlicher Analyse des Bisherigen. Das Neue ist immer anders. Die Frage ist nur, ob anders auch mehr ist, und warum."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Schwächen" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Ein bisschen neugierig :D ...", ""),
                // ("Ich vertraue Kollegen zu sehr, ...",
                //  "... manchmal bemerke ich zu spät, dass jemand die übernommene Aufgabe nicht erfüllt, und dann \
                //  ist es schwer zu korrigieren. Das ruiniert auch den Teamgeist. Deshalb versuche ich, \
                //  Projektmanagement-Werkzeuge einzusetzen, wie gründliche Planung, überall Peer-Review anzuwenden \
                //  und Qualität und Genauigkeit ohne Bevorzugung einzufordern. Meine liberale, offene, \
                //  vorurteilsfreie, Schwächen akzeptierende Natur, die fähig ist, angemessene Kompensation zu \
                //  finden, hilft mir dabei."),
                // ("Ich unterstütze meine Kollegen zu sehr.",
                //  "Das wird von manchen ausgenutzt, und das bringt mich aus dem Gleichgewicht. Nicht gut. In \
                //  solchen Fällen weiß ich, die Unterstützung und den Rat des oberen Managements zu suchen und \
                //  anzunehmen. Ich versuche, das Instrumentarium des Mikromanagements zu vermeiden."),
            ],
            _ => &[
                ("Ein bisschen neugierig :D ...", ""),
                // ("Meine Grundnatur unter Stress ist das Blockieren",
                //  "Von den drei Stresstypen bin ich derjenige, der blockiert und unter Druck nicht einmal \
                //  richtig denken kann. Ich habe versucht, das zu ändern, und habe Techniken zur \
                //  Stressvermeidung, wie gründliche, vorausschauende Planung, Todo-Listen, \
                //  Entspannungsübungen, Pausen, ein rhythmisches Leben, regelmäßige Mahlzeiten und Ruhe \
                //  — aber diese müssen bei mir genau eingehalten werden; der Zeitraum, in dem diese \
                //  Grundlage kippen kann, sollte 2–3 Tage nicht überschreiten. Wenn doch, brauche ich \
                //  etwa einen Monat, um meine Gesundheit wiederherzustellen. Manche Menschen in meinem \
                //  Leben haben das ausgenutzt, deshalb habe ich es verheimlicht, aber in den letzten \
                //  Jahren habe ich begonnen, mich diesbezüglich zu ändern. Ich bin nicht zum fleißigen \
                //  Typ geworden; gelegentlich erlaube ich mir, auf Druck verbal aggressiv zu reagieren, \
                //  und das hilft innerhalb weniger Minuten. Ich beruhige mich und kann wieder leiser \
                //  werden und denken."),
                // ("Ich werde verlegen, manchmal wütend, wenn jemand mich auslacht, ...",
                //  "... besonders wenn ich in der entstandenen, möglicherweise demütigenden Situation hilflos bin. \
                //  Dummheit gepaart mit Böswilligkeit kann mich sehr wütend machen. Das Gleiche empfinde ich, wenn \
                //  ein Stärkerer dies einem Schwächeren antut, aber dann schlucke ich meine Reaktion nicht — ich \
                //  greife ein, manchmal unbedacht, sogar gegen Machtüberlegenheit. Es ist nicht immer richtig, \
                //  aber später kann ich in den Spiegel schauen."),
                // ("Ich werde wütend, wenn jemand mich auslacht, ...",
                //  "... besonders wenn ich in der entstandenen, möglicherweise demütigenden Situation hilflos bin. \
                //  Dummheit gepaart mit Böswilligkeit kann mich sehr wütend machen. Das Gleiche empfinde ich, wenn \
                //  ein Stärkerer dies einem Schwächeren antut, aber dann schlucke ich meine Reaktion nicht — ich \
                //  greife ein, manchmal unbedacht, sogar gegen Machtüberlegenheit. Es ist nicht immer richtig, \
                //  aber später kann ich in den Spiegel schauen."),
                // ("Ich weiß nicht, wo die Grenze bei Qualität liegt.",
                //  "Ich übertreibe es. Ich versuche zu planen, mehrere Versionen zu erstellen und schrittweise zu \
                //  entwickeln — mit Pausen, und ich nehme Feedback sehr ernst, manchmal zu sehr :D Manchmal gebe \
                //  ich etwas jahrelang auf, weil mich Feedback entmutigt hat. Ich habe viele Fäden in meinem \
                //  Leben, kann also auch bewusst Pausen einlegen und auf wirklich hilfreiches Feedback warten."),
                // ("Ich glaube, jeder weiß das, was ich weiß.",
                //  "Ich versuche Dinge zu schnell zu erklären. Ich drehe auf, und die andere Person verliert den \
                //  Faden, wenn sie nicht rechtzeitig signalisiert. Da ich ein ausgebildeter Moderator bin, \
                //  versuche ich das zu vermeiden, aber manchmal kann es vorkommen, dass ich zu schnell vorangehe \
                //  — die erlernten Techniken helfen mir dabei. Ich frage auch zurück und hole mir das Feedback, \
                //  das ich zum Weitermachen brauche. Ich kann geduldig langsamer werden und einen Ansatz wählen, \
                //  den die andere Person versteht. Und ich halte an, wenn nötig."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Hobbys" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Seit meiner Kindheit faszinieren mich Zeichnen, Malerei und Bildhauerei, und ich bringe dies auch meinen Kindern bei)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fotografie", "gettyimages"),
            ("Acrylmalerei", "Miami"),
            ("Keramikherstellung", "Budapest / London"),
            ("Reisen, Wandern", ""),
            ("Astronomie", ""),
            ("Gartenarbeit", ""),
            ("Gastronomie", ""),
            ("Hausautomatisierung", ""),
            ("Pfeifen", "In den letzten Jahren habe ich das Pfeifen gelernt. Manchmal tue ich es. Entschuldigung dafür."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Dies ist eine PWA-App \u{2013} Sie können sie über Ihren Browser als App auf dem Startbildschirm speichern, als wäre es eine native App"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "Dieses PDF wurde mit dieser Webanwendung erstellt. (c) 2006 Finta István und GitHub copilot cowork."
    }
}
