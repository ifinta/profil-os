use super::UiI18n;

pub struct ItalianUi;

impl UiI18n for ItalianUi {
    fn tab_profile(&self) -> &'static str { "Profilo" }
    fn tab_filter(&self) -> &'static str { "Filtro" }
    fn tab_display(&self) -> &'static str { "Visualizzazione" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "Ingegnere meccanico, robotica e informatica" }
    fn profile_title(&self) -> &'static str { "Ingegnere del software" }
    fn profile_location(&self) -> &'static str { "Austria" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Competenze tecniche" }
    fn section_countries(&self) -> &'static str { "Paesi" }
    fn section_languages(&self) -> &'static str { "Competenze linguistiche" }
    fn section_companies(&self) -> &'static str { "Aziende" }
    fn section_certificates(&self) -> &'static str { "Certificati" }
    fn filter_select_all(&self) -> &'static str { "Seleziona tutto" }
    fn filter_clear_all(&self) -> &'static str { "Cancella tutto" }

    fn section_job_roles(&self) -> &'static str { "Ruoli lavorativi" }
    fn section_projects(&self) -> &'static str { "Progetti" }
    fn section_tools(&self) -> &'static str { "Strumenti" }
    fn section_project_experience(&self) -> &'static str { "Esperienza nei progetti" }

    fn section_main_chars(&self) -> &'static str { "Le mie caratteristiche principali" }
    fn role_achievements_title(&self) -> &'static str { "Risultati chiave" }
    fn digital_skills_title(&self) -> &'static str { "Competenze digitali" }
    fn digital_skills_text(&self) -> &'static str {
        "Complete.\n\n\
         SO: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Strumenti di sviluppo, makefile, compilatori (C, C#, C++, un po' di Rust, ...), \
         interpreti (Python, ...), editor di testo (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office e simili), Browser, Applicazioni web, \
         Provider cloud (Vultr, Oracle, ...)\n\
         Applicazioni grafiche, OpenSCAD (progettazione 3D), Eagle (progettazione circuiti), \
         Gimp, strumenti di cattura schermo, strumenti di elaborazione foto, ...\n\
         Conoscenze di base sull'IA, conoscenze avanzate DLT (Distributed Ledger Technology), \
         Stellar Network, smart contract, ... Sviluppo web di base, HTML5, CSS, JavaScript, \
         un po' di React, un po' di NodeJS, ...\n\n\
         Padroneggio rapidamente applicazioni, linguaggi di programmazione e sistemi operativi."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Framework di sviluppo test Test.NET",
             "Successivamente venduto da Bosch a Vector."),
            ("Sincronizzazione della scheda di commutazione lampade SK24",
             "Sincronizzazione in tempo reale dei processi interni della scheda di commutazione lampade del controllo del traffico con le onde sinusoidali della rete elettrica."),
            ("Concetto Vortexledger",
             "Un concetto di registro aperto ed economia basato sul baratto."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Seleziona gli elementi nella scheda Filtro per vedere i dettagli qui." }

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
            "cryptocurrencies" => "Criptovalute / Open Ledger",
            "multimedia" => "Programmazione multimediale",
            "system_design" => "Progettazione di sistemi",
            "project_management" => "Gestione progetti",
            "test_management" => "Gestione test",
            "automated_testing" => "Test automatizzati",
            "manual_testing" => "Test manuali",
            "erp" => "Sistemi ERP",
            "administration" => "Amministrazione di sistema",
            "leading" => "Leadership",
            "auto_test_dev" => "Sviluppo test automatizzati",
            // Countries
            "hungary" => "Ungheria",
            "germany" => "Germania",
            "austria" => "Austria",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "Ungherese",
            "lang_german" => "Tedesco",
            "lang_english" => "Inglese",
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
            "freelancer" => "Libero professionista (2024–2025)",
                        "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "Diploma universitario",
            "cert_pm" => "Certificato PM (PMCC)",
            "cert_sql" => "Fondamenti di database e SQL",
            "cert_js" => "Certificato JavaScript",
            "cert_ai" => "Programmazione con agenti IA",
            "cert_driving" => "Tecnica di guida avanzata",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "Seminario ISTQB",
            "cert_presentation" => "Tecniche di presentazione",
            "cert_access" => "MS Access 2003 (intermedio)",
            "cert_canoe" => "Fondamenti di CANoe",
            "cert_dotnet" => "Corso .NET, C#",
            "cert_moderation" => "Moderazione — fondamenti",
            "cert_daf" => "Tedesco come lingua straniera",
            "cert_germanistik" => "Semestre estivo internazionale di studi germanici",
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
            "wk_freelancer" => "Libero professionista (2024–2025)",
                        "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "Amministratore",
            "jr_sw_dev" => "Sviluppatore software, Architetto",
            "jr_dept_head" => "Capo dipartimento, Architetto di Sistema",
            "jr_tester" => "Tester",
            "jr_test_mgr" => "Responsabile test",
            "jr_test_dev" => "Sviluppatore test",
            "jr_project_mgr" => "Responsabile progetto",
            "jr_tutor" => "Tutore privato",
                        "jr_idea_creator" => "Creatore di idee",
            "jr_investor" => "Investitore",
            "jr_trader" => "Trader",
            "jr_moderator" => "Moderatore",
            // Projects (Sankey)
            "pj_labor" => "Laboratorio",
            "pj_erp_system" => "Sistema ERP",
            "pj_db_finance" => "Deutsche Bank Finanziamento edilizio",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Antiriciclaggio",
            "pj_junction" => "Strumento di controllo incroci",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Imaging medicale",
            "pj_car_body" => "Computer di bordo auto",
            "pj_dcdc" => "Convertitore DC/DC",
            "pj_erp_bosch" => "ERP / Pianificazione risorse",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Computer di bordo camion",
            "pj_test_tools" => "Miglioramento strumenti di test",
            "pj_window_lifter" => "Alzacristalli",
            "pj_contract" => "Contratto (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Carte clienti",
            "pj_e_billing" => "Fatturazione elettronica",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Accettazione mobile veicolo",
            "pj_supplier_inv" => "Controllo fatture fornitori",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Lezioni Open Ledger (ungherese)",
            "pj_ref2" => "Lezioni Crypto (inglese)",
                        "pj_phase1_genesis" => "Genesi di Bitcoin",
            "pj_phase2_altcoins" => "NXT, NEM e Horizon",
            "pj_phase3_iota" => "Era fondativa di IOTA",
            "pj_phase4_rwa" => "Curtly, Byteball e RWA",
            "pj_phase5_space" => "Genesi di Vortexledger",
            "pj_phase6_stellar" => "Stellar Soroban e ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Amministrazione",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embedded",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/server",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Programmazione multimediale",
            "ex_system_design" => "Progettazione di sistemi",
            "ex_project_mgmt" => "Gestione progetti",
            "ex_leading" => "Leadership",
            "ex_manual_test" => "Test manuali",
            "ex_auto_testing" => "Test automatizzati",
            "ex_auto_test_dev" => "Sviluppo test automatizzati",
            "ex_test_mgmt" => "Gestione test",
            // Main Characteristics
            "mc_strengths" => "Punti di forza",
            "mc_weaknesses" => "Punti deboli",
            "mc_achievements" => "Risultati chiave",
            "mc_countries" => "Paesi",
            "mc_languages" => "Competenze linguistiche",
            "mc_certificates" => "Certificati",
            "mc_digital_skills" => "Competenze digitali",
            "mc_hobbies" => "Hobby",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM Debugger",
            "tl_dspace" => "dSPACE Torre di test",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Strumenti Agilent",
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
                        "tl_digital_skills" => "Ampie competenze digitali",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Firmware microcontrollore per sistemi di traffico ed ECU automotive",
            "c_win_gui" => "Applicazioni desktop Windows in C",
            "cpp_win_gui" => "Applicazioni GUI Windows in C++",
            "cpp_linux_server" => "Sviluppo server Linux in C++",
            "csharp" => "C# (.NET) — strumenti di test, ERP, Prüfloader",
            "sql" => "Query su database, procedure memorizzate",
            "rust" => "Rust + Dioxus + WebAssembly per applicazioni web",
            "cryptocurrencies" => "DLT, criptovalute, Stellar Network, concetti di open ledger",
            "multimedia" => "Multimedia e presentazioni interattive",
            "system_design" => "Architettura e progettazione di sistemi per il controllo del traffico",
            "project_management" => "Direzione di team e gestione progetti",
            "test_management" => "Strategia di test, pianificazione e reporting",
            "automated_testing" => "Sviluppo test HW/SW automatizzati",
            "manual_testing" => "Test funzionali e di regressione",
            "erp" => "Sistemi di pianificazione delle risorse aziendali",
            "administration" => "Amministrazione di sistema e di rete",
            "leading" => "Vilati — direzione del dipartimento di sviluppo software",
            "auto_test_dev" => "Bosch — sviluppo di strumenti di test automatizzati",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Libero professionista",
            "lang_hungarian" => "Lingua madre",
            "lang_german" => "Era fluente, non utilizzato da tempo",
            "lang_english" => "Conversazione di base, letteratura tecnica, e-mail, chat",
            "mol" => "Amministrazione del sistema di laboratorio",
            "bako" => "Amministrazione del sistema ERP",
            "teamcom" => "Software multimediale finanziario — Deutsche Bank, Citibank, C&L",
            "vilati" => "Controllo incroci stradali, C embedded, direzione dipartimento",
            "mediso" => "Elaborazione di immagini mediche",
            "bosch" => "Sviluppo e test ECU automotive — Body Computer, alzacristalli",
            "porsche" => "Sistemi di gestione concessionari — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — strumento di test industriale in C#",
            "bitnok" => "Gestione progetto blockchain — VortexLedger",
            "telekom" => "GIS / GeoRoute amministrazione",
            "freelancer" => "Lavori di riferimento freelance\nsuperprof.hu, superprof.com",
                        "vortexledger" => "Banca centrale distribuita — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Laurea in ingegneria",
            "cert_pm" => "Certificato di gestione progetti — PMCC",
            "cert_sql" => "Corso fondamenti di database e SQL",
            "cert_js" => "Certificato di sviluppo JavaScript",
            "cert_ai" => "Corso di programmazione con agenti IA",
            "cert_driving" => "Tecnica di guida avanzata per la sicurezza",
            "cert_scrum" => "Scrum — corso interno PORSCHE",
            "cert_istqb" => "Seminario ISTQB — corso interno Bosch",
            "cert_presentation" => "Tecniche di presentazione — corso Develor",
            "cert_access" => "MS Access 2003 (intermedio) — Controll Training",
            "cert_canoe" => "Fondamenti di CANoe — VECTOR",
            "cert_dotnet" => "Corso .NET, C# — BME",
            "cert_moderation" => "Moderazione — fondamenti — Bosch interno",
            "cert_daf" => "Tedesco come lingua straniera — Università Friedrich Schiller Jena (borsa di studio TEMPUS)",
            "cert_germanistik" => "Semestre estivo internazionale di studi germanici — FSU Jena",
            // Workplace hints
            "wk_mol" => "Amministrazione del sistema di laboratorio",
            "wk_bako" => "Amministrazione del sistema ERP",
            "wk_teamcom" => "Software multimediale finanziario — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Controllo incroci stradali, C embedded, direzione dipartimento",
            "wk_mediso" => "Elaborazione di immagini mediche",
            "wk_bosch" => "Sviluppo e test ECU automotive — Body Computer, alzacristalli",
            "wk_porsche" => "Sistemi di gestione concessionari — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — strumento di test industriale in C#",
            "wk_bitnok" => "Gestione progetto blockchain — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute amministrazione",
            "wk_freelancer" => "Lavori di riferimento freelance",
                        "wk_vortexledger" => "Banca centrale distribuita — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Computer di bordo camion, strumenti di test",
            "jr_test_dev" => "Bosch — Alzacristalli, Computer di bordo camion",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Freelancer — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — sistema di laboratorio",
            "pj_erp_system" => "Bäko-Hungaria — pianificazione risorse aziendali",
            "pj_db_finance" => "Teamcom — Deutsche Bank finanziamento edilizio",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — editor multimediale",
            "pj_citibank" => "Teamcom — antiriciclaggio",
            "pj_junction" => "Vilati — controllo incroci stradali",
            "pj_btc5000" => "Vilati — controllore del traffico",
            "pj_sk24" => "Vilati — scheda commutazione lampade, sincronizzazione in tempo reale",
            "pj_ocit" => "Vilati — direzione dipartimento, standard OCIT",
            "pj_debrecen" => "Vilati — direzione dipartimento, progetto Debrecen",
            "pj_medical" => "Mediso — elaborazione di immagini mediche",
            "pj_car_body" => "Bosch — computer di bordo auto, C embedded",
            "pj_dcdc" => "Bosch — convertitore DC/DC, C embedded",
            "pj_erp_bosch" => "Bosch — pianificazione risorse, C#",
            "pj_test_designer" => "Bosch — strumento di progettazione test, C#",
            "pj_test_net" => "Bosch — framework di sviluppo test, C#",
            "pj_truck_body" => "Bosch — computer di bordo camion, gestione test",
            "pj_test_tools" => "Bosch — miglioramento strumenti di test",
            "pj_window_lifter" => "Bosch — alzacristalli, test automatizzati",
            "pj_contract" => "Porsche — gestione contratti, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/server",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — carte clienti, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — fatturazione elettronica, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/server",
            "pj_mobil_car" => "Porsche — accettazione mobile veicolo, C++ linux/server",
            "pj_supplier_inv" => "Porsche — fatture fornitori, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — strumento di test industriale, C#",
            "pj_vortexledger" => "Bitnök — registro aperto blockchain",
            "pj_georoute" => "Telekom — amministrazione GIS/GeoRoute",
            "pj_ref1" => "Freelancer — tutore privato ungherese\nhttps://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Freelancer — tutore privato in America\nhttps://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — scoperta di Bitcoin, critica al PoW di Greencoin, mining https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (esperimento notarile blockchain estone)",
            "pj_phase3_iota" => "Bitnök — membro fondatore della IOTA Foundation, pagamenti M2M, DAG",
            "pj_phase4_rwa" => "Bitnök — blockchain breve Curtly, token RWA Byteball EMERALD e CHARM",
            "pj_phase5_space" => "Vortexledger — concetto Vortexledger, 3+D, NASA Titan, vita su Venere, Fascia di Kuiper",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, token utility ZSOZSO, valuta distribuita CYBERFORINT https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — applicazioni desktop Windows",
            "ex_c_embedded" => "Vilati, Bosch — firmware microcontrollore",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ server Linux",
            "ex_csharp" => "Bosch, Sigmatek — applicazioni .NET",
            "ex_sql" => "Porsche — database, procedure memorizzate",
            "ex_multimedia" => "Teamcom — presentazioni finanziarie interattive",
            "ex_system_design" => "Vilati — progettazione di sistemi di controllo del traffico",
            "ex_project_mgmt" => "Vilati, Bitnök — gestione progetti",
            "ex_leading" => "Vilati — direzione del dipartimento di sviluppo software",
            "ex_manual_test" => "Bosch, Porsche — test funzionali e di regressione",
            "ex_auto_testing" => "Bosch — test HW/SW automatizzati",
            "ex_auto_test_dev" => "Bosch — sviluppo strumenti di test automatizzati",
            "ex_test_mgmt" => "Bosch — strategia di test, pianificazione e reporting",
            // Main Characteristics hints
            "mc_strengths" => "Competenza, leadership e risoluzione dei problemi",
            "mc_weaknesses" => "Gestione dello stress e limiti personali",
            "mc_achievements" => "Test.NET, sincronizzazione SK24, Vortexledger",
            "mc_countries" => "Ungheria, Germania, Austria, Florida USA",
            "mc_languages" => "Ungherese, tedesco, inglese",
            "mc_certificates" => "Diploma, PM, SQL, JavaScript, IA, guida",
            "mc_digital_skills" => "Competenze digitali complete",
            "mc_hobbies" => "Fotografia, pittura, ceramica, viaggi e altro",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — documentazione, pianificazione",
            "tl_clearcase" => "Bosch — controllo versioni",
            "tl_clearquest" => "Bosch — tracciamento bug",
            "tl_doors" => "Bosch — gestione requisiti",
            "tl_isystem" => "Bosch — debug microcontrollore",
            "tl_dspace" => "Bosch — test HiL",
            "tl_ni_teststand" => "Bosch — test automatizzati",
            "tl_ni_cvi" => "Bosch — test semi-automatici",
            "tl_agilent" => "Bosch — strumenti per test alzacristalli",
            "tl_opentest" => "Bosch — strumento di test automatizzato (ora Vector)",
            "tl_authors_dream" => "Teamcom — editor multimediale",
            "tl_authorware" => "Teamcom — Citibank multimedia",
            "tl_python" => "Bosch — script TestDesigner",
            "tl_snow" => "Telekom — gestione ticket ITSM",
            "tl_keil" => "Vilati — compilatore microcontrollore C167",
            "tl_cosmic" => "Bosch — compilatore microcontrollore automotive",
            "tl_gnu_cc" => "Vilati — firmware OCIT su Linux",
            "tl_tornado" => "Vilati — sviluppo in tempo reale VxWorks",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — programmazione controllori industriali",
            "tl_node_js" => "Bitnök — strumenti registro aperto",
                        "tl_digital_skills" => "Bitnök, Vortexledger — ampie competenze digitali tra blockchain ed economia",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "Genera PDF" }
    fn btn_export(&self) -> &'static str { "Esporta testi" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} Da qui in poi, gli elementi selezionati filtrano il contenuto della scheda Visualizzazione! Se si modifica la selezione dell'azienda, le caselle di controllo sottostanti verranno cancellate automaticamente." }

    fn weaknesses_modal_text(&self) -> &'static str { "Se sei diventato curioso di saperne di più su di me, attendo un invito per poter conversare. Molti potrebbero approfittare delle mie debolezze, per questo preferisco non condividerle pubblicamente. So bene come coprire e gestire queste debolezze. Sono un PM e moderatore formato." }

    fn role_section_label(&self) -> &'static str { "Ruolo" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Architetto Senior Open Ledger",
            "szm" => "Ingegnere del software",
            "tm" => "Responsabile test",
            "ca" => "Padre di famiglia",
            "mt" => "Tutore privato",
            "ic" => "Creatore di idee / Musa",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Architetto Senior Open Ledger",
            "szm" => "Ingegnere del software",
            "tm" => "Responsabile test",
            "ca" => "Padre di famiglia",
            "mt" => "Tutore privato",
            "ic" => "Creatore di idee / Musa",
            _ => "Ingegnere del software",
        }
    }
    fn role_target_title(&self) -> &'static str { "Obiettivo" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "Come ingegnere del software esperto, il mio obiettivo è sfruttare la mia \
                vasta esperienza nella gestione di prodotti e processi in un ruolo di Product \
                Owner. Miro a migliorare l'esperienza utente attraverso l'analisi del feedback \
                dei clienti, le pratiche di sviluppo agile e il pensiero sistemico.",
            "szm" => "Come ingegnere del software esperto con oltre un decennio di esperienza \
                industriale (in particolare in C, C#, C++, SQL, sistemi embedded), desidero \
                applicare le mie conoscenze e le mie capacità innovative di risoluzione dei \
                problemi. Il mio obiettivo è contribuire al successo economico del mio \
                datore di lavoro sviluppando soluzioni software di alta qualità, espandendo \
                continuamente la mia competenza in nuove \
                tecnologie.",
            "tm" => "Con decenni di esperienza nello sviluppo software, possiedo un'ampia \
                esperienza nella gestione dei test in sistemi complessi. La mia competenza \
                copre la pianificazione, la gestione e l'automazione dei processi di test, \
                nonché la garanzia della qualità. Sono esperto in metodologie di test \
                manuali e automatizzati.",
            "ca" => "Salvare il nostro pianeta per le generazioni future, affinché anche \
                loro possano avere l'opportunità di vivere una vita di successo e ammirare \
                e scoprire la natura e gli universi - la nostra realtà. Per questo utilizzo tutti gli strumenti \
                disponibili, che si tratti di innovazione tecnologica, attivismo politico \
                o cooperazione comunitaria. È importante trasmettere i nostri valori \
                ai miei figli.",
            "mt" => "Provengo da una famiglia di insegnanti. Mio nonno, István Finta, era \
                responsabile dell’ispezione scolastica a Marosvásárhely (Târgu Mureș) e \
                insegnava a Kisbárkány e Balatonakarattya — la sua memoria è onorata a \
                Kisbárkány ancora oggi. Mio padre, István László Finta, era maestro orafo \
                e anche insegnante. Insegnò l’oreficeria a mia madre, e a volte mi metteva \
                sulle sue ginocchia per osservare il suo lavoro — potevo persino saldare o \
                usare la pressa, già da bambino piccolo. La ceramica e la pittura acrilica \
                sono diventate i miei hobby grazie all’abilità ereditata dai miei genitori \
                e trasmessa ai miei figli. Quando ho imparato a leggere, ho letto gli appunti \
                universitari di mia zia Ági sugli algoritmi, ho gustato le possibilità nascoste \
                negli algoritmi, e questo ha gettato le basi della mia futura professione. \
                Ho imparato quanto sia importante trasmettere il sapere, e anche come \
                apprenderlo con motivazione. Prima della Florida, ho deciso di utilizzare la \
                mia esperienza e le conoscenze acquisite nel campo delle criptovalute anche \
                nell’insegnamento, per introdurre altri ai meravigliosi e maestosi segreti \
                di questo mondo.",
            "ic" => "Alcuni mi considerano troppo sensibile, altri troppo intelligente, perché sono \
                davvero percettivo — non solo verso i miei problemi e idee, ma anche verso quelli degli \
                altri. Quando qualcosa mi cattura così, inizia a correre un filo dentro di me che cerca \
                la vera causa, e comincio involontariamente a osservare il mondo anche attraverso questo \
                filo. Più tardi, un'analisi del genere porta solitamente frutti, a volte decenni dopo. \
                All'università ho imparato metodi che moltiplicano queste capacità con tecniche come la \
                moderazione, il brainstorming, la FMEA, ... e ho anche le mie tecniche personali.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Punti di forza" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Gestione prodotti e processi",
                 "Esperienza nello sviluppo, supporto e ottimizzazione di vari sistemi bancari e automotive."),
                ("Pensiero analitico",
                 "Risoluzione di compiti complessi di programmazione a livello software e hardware."),
                ("Precisione e attenzione ai dettagli",
                 "Lavoro meticoloso e documentazione accurata."),
                ("Collaborazione e comunicazione",
                 "Esperienza nella direzione di team di sviluppo e cooperazione con dipartimenti trasversali."),
                ("Ambiente agile",
                 "Conoscenza dei canali digitali e degli ambienti di sviluppo agile."),
            ],
            "szm" => &[
                ("Sviluppo e test software",
                 "Ampia esperienza con C, C++, C# inclusa la sincronizzazione di sistemi in tempo reale e lo sviluppo di framework di test automatizzati."),
                ("Pensiero sistemico",
                 "Formazione in ingegneria meccanica che supporta la programmazione a livello hardware e la comprensione di sistemi meccatronici complessi."),
                ("Gestione progetti e leadership",
                 "Direzione di dipartimenti di sviluppo software, coordinamento test di sistema, metodologie Scrum e ISTQB."),
                ("Diversità tecnologica",
                 "Competenza in Linux, Windows, SQL, sviluppo web e concetti DLT."),
                ("Risoluzione dei problemi",
                 "Apprendimento rapido con eccellenti capacità di debug e troubleshooting."),
            ],
            "tm" => &[
                ("Approccio orientato alla qualità",
                 "Impegno per i più alti standard professionali (ISTQB, standard interni Bosch)."),
                ("Risoluzione proattiva dei problemi",
                 "Analisi sistematica e persistente delle cause profonde, ricerca di soluzioni ottimali o compromessi."),
                ("Prototipi e framework",
                 "Progettazione e implementazione di framework di test interni (es. Test.NET) per l'automazione dei test."),
                ("Strategia di test realistica",
                 "Allineamento della validazione dell'ambiente di test con le tempistiche di produzione dei risultati dei test durante la pianificazione."),
            ],
            "ca" => &[
                ("Perseveranza",
                 "Un approccio persistente e determinato per raggiungere gli obiettivi."),
                ("Comprensione verso gli altri",
                 "Empatia e apertura verso i membri della famiglia e della comunità."),
                ("Profonda umanità",
                 "Rispetto per i valori umani e ricerca di una convivenza armoniosa."),
                ("Disponibilità al compromesso e creatività",
                 "Pensiero flessibile e ricerca di soluzioni creative per le sfide quotidiane."),
                ("Senso visivo, percezione spaziale, sensibilità estetica",
                 "Sensibilità per la bellezza e le forme, che si riflette anche nelle attività hobbistiche."),
            ],
            "mt" => &[
                ("Esperienza nel seguire le tecnologie all’avanguardia",
                 "Il mio professore al liceo (László Marx, figlio del fisico György Marx) ha \
                 consapevolmente orientato la mia attenzione verso le tecnologie all’avanguardia. \
                 Da allora seguo l’evoluzione dell’informatica in modo consapevole. Già nel 1983 \
                 insegnavo informatica al liceo Kaffka Margit. Basic/codice macchina Z80 per \
                 l’HT1080Z (l’equivalente ungherese del TRS80). Dal 2011 seguo il settore \
                 emergente della fintech. Allora decisi di seguire e guidare questo tema come \
                 ingegnere identificato per nome, pubblicando principalmente con i nomi ifinta \
                 e ifinta66."),
                ("Pazienza ed empatia",
                 "Adattamento al ritmo di apprendimento di ogni studente."),
                ("Approccio pratico",
                 "Attenzione a esercizi pratici ed esempi reali."),
                ("Capacità comunicative",
                 "Spiegazione chiara e comprensibile di concetti tecnici complessi."),
            ],
            "ic" => &[
                ("Sensibilità, creatività e perseveranza",
                 "Sono percettivo ai problemi e alle idee, cerco soluzioni creative e lavoro con perseveranza verso i miei obiettivi."),
                ("Pazienza ed empatia",
                 "Trovo modi per comprendere i problemi e le idee degli altri, e in collaborazione — o da solo — la soluzione prende forma."),
                ("Laurea in ingegneria, strumenti, approccio pratico",
                 "Una laurea in ingegneria meccanica con profonda competenza in elettronica e IT e ampia conoscenza degli strumenti mi permette di trovare soluzioni pratiche a problemi complessi."),
                ("Capacità comunicative",
                 "Approccio a concetti complessi in modo semplice e comprensibile. Rispetto per il ruolo della documentazione e conoscenza delle esigenze di documentazione di culture diverse."),
                ("Familiarità con tecniche radicali e applicazione pratica",
                 "A volte un problema può essere delineato chiaramente solo dopo aver cancellato la lavagna. Mentre qualcuno lotta con i dettagli, io penso anche al nodo gordiano."),
                ("Background culturale diversificato, molteplici prospettive, lavoro di squadra",
                 "Culture orientali, Arti, Europa, USA — esperienze da ambienti molto diversi, indispensabili per trovare la novità. Rispetto per la diversità, basato su un'analisi approfondita di ciò che è venuto prima."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Punti deboli" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Un po' curioso :D ...", ""),
                // ("Mi fido troppo dei colleghi, ...",
                //  "... a volte noto troppo tardi che qualcuno non sta svolgendo il compito assunto, e a quel \
                //  punto è difficile correggere. Questo rovina anche lo spirito di squadra. Per questo cerco di \
                //  usare strumenti di project management, come una pianificazione accurata, l'applicazione della \
                //  peer review ovunque e la richiesta di qualità e precisione senza favoritismi. La mia natura \
                //  liberale, aperta, senza pregiudizi, che accetta le debolezze e sa trovare una compensazione \
                //  adeguata, mi aiuta in questo."),
                // ("Supporto troppo i miei colleghi.",
                //  "Alcuni tendono ad approfittarne, e questo mi destabilizza. Non va bene. In questi casi so \
                //  cercare e accettare il supporto e il consiglio della direzione superiore. Cerco di evitare \
                //  gli strumenti del micromanagement."),
            ],
            _ => &[
                ("Un po' curioso :D ...", ""),
                // ("La mia natura di base sotto stress è bloccarmi",
                //  "Dei tre tipi di stress, sono quello che si blocca e non riesce nemmeno a pensare \
                //  correttamente sotto pressione. Ho provato a cambiare questo aspetto e ho tecniche per \
                //  evitare lo stress: pianificazione accurata e lungimirante, liste di cose da fare, \
                //  esercizi di rilassamento, pause, vita ritmica, pasti e riposo regolari — ma nel mio \
                //  caso queste basi devono essere mantenute con precisione; il periodo in cui questa \
                //  base può crollare non deve superare i 2–3 giorni. Se succede, mi serve circa un \
                //  mese per ripristinare la mia salute. Alcune persone nella mia vita ne hanno \
                //  approfittato, per questo lo nascondevo, ma negli ultimi anni ho iniziato a cambiare \
                //  in questo senso. Non sono diventato il tipo diligente; occasionalmente mi permetto \
                //  di reagire verbalmente in modo aggressivo alla pressione, e questo aiuta in pochi \
                //  minuti. Mi calmo e riesco ad abbassare i toni e a pensare di nuovo."),
                // ("Mi imbarazzo, a volte mi arrabbio, quando qualcuno ride di me, ...",
                //  "... soprattutto quando sono impotente nella situazione, che può essere umiliante. La stupidità \
                //  unita alla cattiveria può farmi arrabbiare molto. Provo lo stesso quando un più forte fa \
                //  questo a un più debole, ma allora non ingoio la mia reazione — intervengo, a volte \
                //  avventatamente, anche contro un vantaggio di potere. Non è sempre giusto, ma dopo posso \
                //  guardarmi allo specchio."),
                // ("Mi arrabbio quando qualcuno ride di me, ...",
                //  "... soprattutto quando sono impotente nella situazione, che può essere umiliante. La stupidità \
                //  unita alla cattiveria può farmi arrabbiare molto. Provo lo stesso quando un più forte fa \
                //  questo a un più debole, ma allora non ingoio la mia reazione — intervengo, a volte \
                //  avventatamente, anche contro un vantaggio di potere. Non è sempre giusto, ma dopo posso \
                //  guardarmi allo specchio."),
                // ("Non so dove sia il limite nella qualità.",
                //  "Esagero. Cerco di pianificare, creare più versioni e sviluppare per fasi — con pause, \
                //  e prendo il feedback molto seriamente, a volte troppo :D A volte abbandono qualcosa per \
                //  anni perché il feedback mi ha scoraggiato. Ho molti fili nella mia vita, quindi posso anche \
                //  inserire pause razionalmente e aspettare il feedback veramente utile."),
                // ("Credo che tutti sappiano quello che so io.",
                //  "Cerco di spiegare le cose troppo in fretta. Mi accelero, e l'altra persona perde il filo \
                //  se non segnala in tempo. Essendo un moderatore formato, cerco di evitarlo, ma a volte può \
                //  succedere che vado troppo veloce — le tecniche apprese mi aiutano a evitarlo. Faccio anche \
                //  domande di ritorno e ottengo il feedback necessario per proseguire. Posso rallentare \
                //  pazientemente, scegliendo un approccio che l'altra persona capisce. E mi fermo se \
                //  necessario."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Hobby" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Fin dall'infanzia sono affascinato dal disegno, dalla pittura e dalla scultura, e insegno questo anche ai miei figli)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fotografia", "gettyimages"),
            ("Pittura acrilica", "Miami"),
            ("Produzione di ceramiche", "Budapest / Londra"),
            ("Viaggi, escursioni", ""),
            ("Astronomia", ""),
            ("Giardinaggio", ""),
            ("Gastronomia", ""),
            ("Domotica", ""),
            ("Fischiettare", "Negli ultimi anni ho imparato a fischiettare. Lo faccio a volte. Scusate per questo."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Questa è un\u{2019}app PWA \u{2014} puoi salvarla dal browser sulla schermata principale del telefono come un\u{2019}app nativa"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "Questo PDF è stato creato con questa applicazione web. (c) 2006 Finta István e GitHub copilot cowork."
    }
}
