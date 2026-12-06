use super::UiI18n;

pub struct FrenchUi;

impl UiI18n for FrenchUi {
    fn tab_profile(&self) -> &'static str { "Profil" }
    fn tab_filter(&self) -> &'static str { "Filtre" }
    fn tab_display(&self) -> &'static str { "Affichage" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "Ingénieur diplômé en génie mécanique, robotique et informatique" }
    fn profile_title(&self) -> &'static str { "Ingénieur logiciel" }
    fn profile_location(&self) -> &'static str { "Autriche" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Compétences techniques" }
    fn section_countries(&self) -> &'static str { "Pays" }
    fn section_languages(&self) -> &'static str { "Compétences linguistiques" }
    fn section_companies(&self) -> &'static str { "Entreprises" }
    fn section_certificates(&self) -> &'static str { "Certificats" }
    fn filter_select_all(&self) -> &'static str { "Tout sélectionner" }
    fn filter_clear_all(&self) -> &'static str { "Tout effacer" }

    fn section_job_roles(&self) -> &'static str { "Postes" }
    fn section_projects(&self) -> &'static str { "Projets" }
    fn section_tools(&self) -> &'static str { "Outils" }
    fn section_project_experience(&self) -> &'static str { "Expérience projet" }

    fn section_main_chars(&self) -> &'static str { "Mes principales caractéristiques" }
    fn role_achievements_title(&self) -> &'static str { "Réalisations clés" }
    fn digital_skills_title(&self) -> &'static str { "Compétences numériques" }
    fn digital_skills_text(&self) -> &'static str {
        "Complètes.\n\n\
         OS : Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Outils de développement, makefiles, compilateurs (C, C#, C++, un peu de Rust, ...), \
         interpréteurs (Python, ...), éditeurs de texte (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office et similaires également), Navigateurs, \
         Applications web, Fournisseurs cloud (Vultr, Oracle, ...)\n\
         Applications graphiques, OpenSCAD (conception 3D), Eagle (conception de circuits), \
         Gimp, outils de capture d'écran, outils de retouche photo, ...\n\
         Connaissances de base en IA, connaissances avancées en DLT (Distributed Ledger \
         Technology), Stellar Network, smart contracts, ... Développement web de base, \
         HTML5, CSS, JavaScript, un peu de React, un peu de NodeJS, ...\n\n\
         Je maîtrise rapidement les applications, langages de programmation et systèmes d'exploitation."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Framework de développement de tests Test.NET",
             "Vendu ultérieurement par Bosch à Vector."),
            ("Synchronisation de la carte de commutation de lampes SK24",
             "Synchronisation en temps réel des processus internes de la carte de commutation de lampes de contrôle du trafic avec les ondes sinusoïdales du réseau électrique."),
            ("Concept Vortexledger",
             "Un concept de registre ouvert et d'économie basé sur le troc."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Sélectionnez des éléments dans l'onglet Filtre pour voir les détails ici." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (embarqué)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Serveur)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Cryptomonnaies / Open Ledger",
            "multimedia" => "Programmation multimédia",
            "system_design" => "Conception de systèmes",
            "project_management" => "Gestion de projet",
            "test_management" => "Gestion de tests",
            "automated_testing" => "Tests automatisés",
            "manual_testing" => "Tests manuels",
            "erp" => "Systèmes ERP",
            "administration" => "Administration système",
            "leading" => "Direction",
            "auto_test_dev" => "Développement de tests automatisés",
            // Countries
            "hungary" => "Hongrie",
            "germany" => "Allemagne",
            "austria" => "Autriche",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "Hongrois",
            "lang_german" => "Allemand",
            "lang_english" => "Anglais",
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
            "freelancer" => "Freelance (2024–2025)",
                        "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "Diplôme universitaire",
            "cert_pm" => "Certificat PM (PMCC)",
            "cert_sql" => "Bases de données et SQL — Fondamentaux",
            "cert_js" => "Certificat JavaScript",
            "cert_ai" => "Programmation avec des agents IA",
            "cert_driving" => "Technique de conduite avancée",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "Séminaire ISTQB",
            "cert_presentation" => "Techniques de présentation",
            "cert_access" => "MS Access 2003 (intermédiaire)",
            "cert_canoe" => "Bases de CANoe",
            "cert_dotnet" => "Cours .NET, C#",
            "cert_moderation" => "Modération — bases",
            "cert_daf" => "Allemand langue étrangère",
            "cert_germanistik" => "Semestre international d'été en études germaniques",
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
            "wk_freelancer" => "Freelance (2024–2025)",
                        "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "Administrateur",
            "jr_sw_dev" => "Développeur logiciel, Architecte",
            "jr_dept_head" => "Chef de département, Architecte Système",
            "jr_tester" => "Testeur",
            "jr_test_mgr" => "Responsable de tests",
            "jr_test_dev" => "Développeur de tests",
            "jr_project_mgr" => "Chef de projet",
            "jr_tutor" => "Professeur particulier",
                        "jr_idea_creator" => "Créateur d'idées",
            "jr_investor" => "Investisseur",
            "jr_trader" => "Trader",
            "jr_moderator" => "Modérateur",
            // Projects (Sankey)
            "pj_labor" => "Laboratoire",
            "pj_erp_system" => "Système ERP",
            "pj_db_finance" => "Deutsche Bank Financement immobilier",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Anti-blanchiment",
            "pj_junction" => "Outil de contrôle de carrefour",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Imagerie médicale",
            "pj_car_body" => "Ordinateur de bord voiture",
            "pj_dcdc" => "Convertisseur DC/DC",
            "pj_erp_bosch" => "ERP / Planification des ressources",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Ordinateur de bord camion",
            "pj_test_tools" => "Amélioration des outils de test",
            "pj_window_lifter" => "Lève-vitre",
            "pj_contract" => "Contrat (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Cartes clients",
            "pj_e_billing" => "Facturation électronique",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Prise en charge mobile de véhicule",
            "pj_supplier_inv" => "Contrôle des factures fournisseurs",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Cours Open Ledger (hongrois)",
            "pj_ref2" => "Cours Crypto (anglais)",
                        "pj_phase1_genesis" => "Genèse du Bitcoin",
            "pj_phase2_altcoins" => "NXT, NEM et Horizon",
            "pj_phase3_iota" => "Période fondatrice d'IOTA",
            "pj_phase4_rwa" => "Curtly, Byteball et RWA",
            "pj_phase5_space" => "Genèse de Vortexledger",
            "pj_phase6_stellar" => "Stellar Soroban et ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Administration",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embarqué",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/serveur",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Programmation multimédia",
            "ex_system_design" => "Conception de systèmes",
            "ex_project_mgmt" => "Gestion de projet",
            "ex_leading" => "Direction",
            "ex_manual_test" => "Tests manuels",
            "ex_auto_testing" => "Tests automatisés",
            "ex_auto_test_dev" => "Développement de tests automatisés",
            "ex_test_mgmt" => "Gestion de tests",
            // Main Characteristics
            "mc_strengths" => "Points forts",
            "mc_weaknesses" => "Points faibles",
            "mc_achievements" => "Réalisations clés",
            "mc_countries" => "Pays",
            "mc_languages" => "Compétences linguistiques",
            "mc_certificates" => "Certificats",
            "mc_digital_skills" => "Compétences numériques",
            "mc_hobbies" => "Loisirs",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM Debugger",
            "tl_dspace" => "dSPACE Tour de test",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Instruments Agilent",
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
                        "tl_digital_skills" => "Compétences numériques étendues",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Firmware microcontrôleur pour systèmes de trafic et ECU automobiles",
            "c_win_gui" => "Applications de bureau Windows en C",
            "cpp_win_gui" => "Applications GUI Windows en C++",
            "cpp_linux_server" => "Développement serveur Linux en C++",
            "csharp" => "C# (.NET) — outils de test, ERP, Prüfloader",
            "sql" => "Requêtes de bases de données, procédures stockées",
            "rust" => "Rust + Dioxus + WebAssembly pour applications web",
            "cryptocurrencies" => "DLT, cryptomonnaies, Stellar Network, concepts d’open ledger",
            "multimedia" => "Multimédia et présentations interactives",
            "system_design" => "Architecture et conception de systèmes pour le contrôle du trafic",
            "project_management" => "Direction d'équipe et gestion de projet",
            "test_management" => "Stratégie de test, planification et reporting",
            "automated_testing" => "Développement de tests HW/SW automatisés",
            "manual_testing" => "Tests fonctionnels et de régression",
            "erp" => "Systèmes de planification des ressources d'entreprise",
            "administration" => "Administration système et réseau",
            "leading" => "Vilati — direction du département développement logiciel",
            "auto_test_dev" => "Bosch — développement d'outils de test automatisés",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Freelance",
            "lang_hungarian" => "Langue maternelle",
            "lang_german" => "Était courant, longtemps inutilisé",
            "lang_english" => "Conversation de base, littérature technique, e-mail, chat",
            "mol" => "Administration du système de laboratoire",
            "bako" => "Administration du système ERP",
            "teamcom" => "Logiciel multimédia financier — Deutsche Bank, Citibank, C&L",
            "vilati" => "Contrôle de carrefour, C embarqué, direction de département",
            "mediso" => "Traitement d'images médicales",
            "bosch" => "Développement et test ECU automobile — Body Computers, lève-vitres",
            "porsche" => "Systèmes de gestion de concessionnaires — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — outil de test industriel en C#",
            "bitnok" => "Gestion de projet blockchain — VortexLedger",
            "telekom" => "GIS / GeoRoute administration",
            "freelancer" => "Travaux de référence freelance — superprof.hu, superprof.com",
                        "vortexledger" => "Banque centrale distribuée — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Diplôme universitaire d'ingénieur",
            "cert_pm" => "Certificat de gestion de projet — PMCC",
            "cert_sql" => "Cours de fondamentaux bases de données et SQL",
            "cert_js" => "Certificat de développement JavaScript",
            "cert_ai" => "Cours de programmation avec des agents IA",
            "cert_driving" => "Technique de conduite avancée pour la sécurité",
            "cert_scrum" => "Scrum — cours interne PORSCHE",
            "cert_istqb" => "Séminaire ISTQB — cours interne Bosch",
            "cert_presentation" => "Techniques de présentation — cours Develor",
            "cert_access" => "MS Access 2003 (intermédiaire) — Controll Training",
            "cert_canoe" => "Bases de CANoe — VECTOR",
            "cert_dotnet" => "Cours .NET, C# — BME",
            "cert_moderation" => "Modération — bases — Bosch interne",
            "cert_daf" => "Allemand langue étrangère — Université Friedrich Schiller Iéna (bourse TEMPUS)",
            "cert_germanistik" => "Semestre international d'été en études germaniques — FSU Iéna",
            // Workplace hints
            "wk_mol" => "Administration du système de laboratoire",
            "wk_bako" => "Administration du système ERP",
            "wk_teamcom" => "Logiciel multimédia financier — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Contrôle de carrefour, C embarqué, direction de département",
            "wk_mediso" => "Traitement d'images médicales",
            "wk_bosch" => "Développement et test ECU automobile — Body Computers, lève-vitres",
            "wk_porsche" => "Systèmes de gestion de concessionnaires — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — outil de test industriel en C#",
            "wk_bitnok" => "Gestion de projet blockchain — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute administration",
            "wk_freelancer" => "Travaux de référence freelance",
                        "wk_vortexledger" => "Banque centrale distribuée — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Ordinateur de bord camion, outils de test",
            "jr_test_dev" => "Bosch — Lève-vitre, Ordinateur de bord camion",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Freelance — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — système de laboratoire",
            "pj_erp_system" => "Bäko-Hungaria — planification des ressources d'entreprise",
            "pj_db_finance" => "Teamcom — Deutsche Bank financement immobilier",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — éditeur multimédia",
            "pj_citibank" => "Teamcom — anti-blanchiment d'argent",
            "pj_junction" => "Vilati — contrôle de carrefour",
            "pj_btc5000" => "Vilati — contrôleur de trafic",
            "pj_sk24" => "Vilati — carte de commutation de lampes, synchronisation temps réel",
            "pj_ocit" => "Vilati — direction de département, standard OCIT",
            "pj_debrecen" => "Vilati — direction de département, projet Debrecen",
            "pj_medical" => "Mediso — traitement d'images médicales",
            "pj_car_body" => "Bosch — ordinateur de bord voiture, C embarqué",
            "pj_dcdc" => "Bosch — convertisseur DC/DC, C embarqué",
            "pj_erp_bosch" => "Bosch — planification des ressources, C#",
            "pj_test_designer" => "Bosch — outil de conception de tests, C#",
            "pj_test_net" => "Bosch — framework de développement de tests, C#",
            "pj_truck_body" => "Bosch — ordinateur de bord camion, gestion de tests",
            "pj_test_tools" => "Bosch — amélioration des outils de test",
            "pj_window_lifter" => "Bosch — lève-vitre, tests automatisés",
            "pj_contract" => "Porsche — gestion de contrats, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/serveur",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — cartes clients, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — facturation électronique, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/serveur",
            "pj_mobil_car" => "Porsche — prise en charge mobile de véhicule, C++ linux/serveur",
            "pj_supplier_inv" => "Porsche — contrôle factures fournisseurs, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — outil de test industriel, C#",
            "pj_vortexledger" => "Bitnök — registre ouvert blockchain",
            "pj_georoute" => "Telekom — administration GIS/GeoRoute",
            "pj_ref1" => "Freelance — professeur particulier hongrois — https://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Freelance — professeur particulier en Amérique — https://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — découverte du Bitcoin, critique du PoW Greencoin, minage https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (expérience notariale blockchain estonienne)",
            "pj_phase3_iota" => "Bitnök — membre fondateur de l'IOTA Foundation, paiement M2M, DAG",
            "pj_phase4_rwa" => "Bitnök — blockchain courte Curtly, tokens RWA Byteball EMERALD et CHARM",
            "pj_phase5_space" => "Vortexledger — concept Vortexledger, 3+D, NASA Titan, vie sur Vénus, ceinture de Kuiper",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, token utilitaire ZSOZSO, monnaie distribuée CYBERFORINT https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — applications de bureau Windows",
            "ex_c_embedded" => "Vilati, Bosch — firmware microcontrôleur",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ serveur Linux",
            "ex_csharp" => "Bosch, Sigmatek — applications .NET",
            "ex_sql" => "Porsche — bases de données, procédures stockées",
            "ex_multimedia" => "Teamcom — présentations financières interactives",
            "ex_system_design" => "Vilati — conception de systèmes de contrôle du trafic",
            "ex_project_mgmt" => "Vilati, Bitnök — gestion de projet",
            "ex_leading" => "Vilati — direction du département développement logiciel",
            "ex_manual_test" => "Bosch, Porsche — tests fonctionnels et de régression",
            "ex_auto_testing" => "Bosch — tests HW/SW automatisés",
            "ex_auto_test_dev" => "Bosch — développement d'outils de test automatisés",
            "ex_test_mgmt" => "Bosch — stratégie de test, planification et reporting",
            // Main Characteristics hints
            "mc_strengths" => "Expertise, leadership et résolution de problèmes",
            "mc_weaknesses" => "Gestion du stress et limites personnelles",
            "mc_achievements" => "Test.NET, synchronisation SK24, Vortexledger",
            "mc_countries" => "Hongrie, Allemagne, Autriche, Florida (US)",
            "mc_languages" => "Hongrois, allemand, anglais",
            "mc_certificates" => "Diplôme, PM, SQL, JavaScript, IA, conduite",
            "mc_digital_skills" => "Compétences numériques complètes",
            "mc_hobbies" => "Photographie, peinture, céramique, voyages et plus",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — documentation, planification",
            "tl_clearcase" => "Bosch — contrôle de version",
            "tl_clearquest" => "Bosch — suivi de bogues",
            "tl_doors" => "Bosch — gestion des exigences",
            "tl_isystem" => "Bosch — débogage microcontrôleur",
            "tl_dspace" => "Bosch — tests HiL",
            "tl_ni_teststand" => "Bosch — tests automatisés",
            "tl_ni_cvi" => "Bosch — tests semi-automatiques",
            "tl_agilent" => "Bosch — instruments pour test de lève-vitre",
            "tl_opentest" => "Bosch — outil de test automatisé (maintenant Vector)",
            "tl_authors_dream" => "Teamcom — éditeur multimédia",
            "tl_authorware" => "Teamcom — Citibank multimédia",
            "tl_python" => "Bosch — scripts TestDesigner",
            "tl_snow" => "Telekom — gestion de tickets ITSM",
            "tl_keil" => "Vilati — compilateur microcontrôleur C167",
            "tl_cosmic" => "Bosch — compilateur microcontrôleur automobile",
            "tl_gnu_cc" => "Vilati — firmware OCIT sous Linux",
            "tl_tornado" => "Vilati — développement temps réel VxWorks",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — programmation de contrôleurs industriels",
            "tl_node_js" => "Bitnök — outils de registre ouvert",
                        "tl_digital_skills" => "Bitnök, Vortexledger — compétences numériques étendues en blockchain et économie",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "Générer le PDF" }
    fn btn_export(&self) -> &'static str { "Exporter les textes" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} À partir d'ici, les éléments cochés filtrent le contenu de l'onglet Affichage ! Si vous modifiez la sélection d'entreprise, les cases à cocher ci-dessous seront automatiquement décochées." }

    fn weaknesses_modal_text(&self) -> &'static str { "Si vous êtes devenu curieux d'en savoir plus sur moi, j'attends une invitation pour que nous puissions discuter. Beaucoup pourraient exploiter mes faiblesses, c'est pourquoi je préfère ne pas les partager publiquement. Je sais bien comment couvrir et gérer ces faiblesses. Je suis un PM et modérateur formé." }

    fn role_section_label(&self) -> &'static str { "Rôle" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Architecte Senior Open Ledger",
            "szm" => "Ingénieur logiciel",
            "tm" => "Responsable de tests",
            "ca" => "Père de famille",
            "mt" => "Professeur particulier",
            "ic" => "Créateur d'idées / Muse",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Architecte Senior Open Ledger",
            "szm" => "Ingénieur logiciel",
            "tm" => "Responsable de tests",
            "ca" => "Père de famille",
            "mt" => "Professeur particulier",
            "ic" => "Créateur d'idées / Muse",
            _ => "Ingénieur logiciel",
        }
    }
    fn role_target_title(&self) -> &'static str { "Objectif" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "En tant qu'ingénieur logiciel expérimenté, mon objectif est de mettre à \
                profit ma vaste expérience en gestion de produits et de processus dans un rôle \
                de Product Owner. Je vise à améliorer l'expérience utilisateur par l'analyse \
                des retours clients, les pratiques de développement agile et la pensée systémique.",
            "szm" => "En tant qu'ingénieur logiciel expérimenté avec plus d'une décennie \
                d'expérience industrielle (notamment en C, C#, C++, SQL, systèmes embarqués), \
                je souhaite appliquer mes connaissances et mes compétences innovantes en \
                résolution de problèmes. Mon objectif est de contribuer au succès \
                économique de mon employeur en développant des solutions logicielles de \
                haute qualité tout en élargissant continuellement \
                mon expertise dans les nouvelles technologies.",
            "tm" => "Avec des décennies d'expérience en développement logiciel, je possède \
                une vaste expérience en gestion de tests dans des systèmes complexes. Mon \
                expertise couvre la planification, la gestion et l'automatisation des processus \
                de test, ainsi que l'assurance qualité. Je maîtrise les méthodologies de test \
                manuelles et automatisées.",
            "ca" => "Sauver notre planète pour les générations futures, afin qu'elles \
                puissent aussi avoir la possibilité de vivre une vie réussie et d'admirer \
                et d'explorer la nature et les univers - notre réalité. J'utilise tous les outils disponibles \
                pour cela, qu'il s'agisse d'innovation technologique, d'activisme politique \
                ou de coopération communautaire. Il est important de transmettre nos \
                valeurs à mes enfants.",
            "mt" => "Je viens d’une famille d’enseignants. Mon grand-père, István Finta, était \
                chargé de l’inspection scolaire à Marosvásárhely (Târgu Mureș) et enseignait à \
                Kisbárkány et Balatonakarattya — sa mémoire est honorée à Kisbárkány encore \
                aujourd’hui. Mon père, István László Finta, était maître orfèvre et également \
                enseignant. Il a appris l’orfèvrerie à ma mère, et parfois il me prenait sur ses \
                genoux pour que j’observe son travail — je pouvais même souder ou utiliser la \
                presse, déjà tout petit. La poterie et la peinture acrylique sont devenues mes \
                hobbies grâce à l’habileté héritée de mes parents et transmise à mes enfants. \
                Quand j’ai appris à lire, j’ai lu les notes universitaires de ma tante Ági sur \
                les algorithmes, j’ai savouré les possibilités cachées dans les algorithmes, et \
                cela a posé les fondements de ma future carrière. J’ai appris l’importance de \
                transmettre le savoir, et aussi comment l’apprendre avec motivation. Avant la \
                Floride, j’ai décidé d’utiliser mon expérience et mes connaissances acquises dans \
                le domaine des cryptomonnaies également dans l’enseignement, pour initier d’autres \
                aux merveilleux et impressionnants secrets de ce monde.",
            "ic" => "Certains me trouvent trop sensible, d'autres trop intelligent, car je suis \
                vraiment réceptif — non seulement à mes propres problèmes et idées, mais aussi à ceux des \
                autres. Quand quelque chose me touche ainsi, un fil commence à courir en moi, cherchant la \
                véritable cause, et je commence involontairement à observer le monde à travers ce fil. Plus \
                tard, une telle analyse porte généralement ses fruits, parfois des décennies plus tard. À \
                l'université, j'ai appris des méthodes qui multiplient ces capacités avec des techniques \
                comme la modération, le brainstorming, l'AMDEC, ... et j'ai aussi mes propres techniques. \
                Parfois je ne m'en rends même pas compte et je trouve une solution, je la note, j'en \
                discute plus tard avec les parties prenantes, et j'apprends du retour d'expérience que je \
                prends très au sérieux — bien que parfois je l'écarte en faveur d'un compromis judicieux.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Points forts" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Gestion de produits et de processus",
                 "Expérience dans le développement, le support et l'optimisation de divers systèmes bancaires et automobiles."),
                ("Pensée analytique",
                 "Résolution de tâches de programmation logicielle et matérielle complexes."),
                ("Précision et attention au détail",
                 "Travail méticuleux et documentation précise."),
                ("Collaboration et communication",
                 "Expérience dans la direction d'équipes de développement et la coopération avec des départements transversaux."),
                ("Environnement agile",
                 "Connaissance des canaux numériques et des environnements de développement agile."),
            ],
            "szm" => &[
                ("Développement et test logiciel",
                 "Large expérience avec C, C++, C# incluant la synchronisation de systèmes temps réel et le développement de frameworks de test automatisés."),
                ("Pensée systémique",
                 "Formation en génie mécanique soutenant la programmation au niveau matériel et la compréhension de systèmes mécatroniques complexes."),
                ("Gestion de projet et leadership",
                 "Direction de départements de développement logiciel, coordination de tests système, méthodologies Scrum et ISTQB."),
                ("Diversité technologique",
                 "Maîtrise de Linux, Windows, SQL, développement web et concepts DLT."),
                ("Résolution de problèmes",
                 "Apprentissage rapide avec d'excellentes compétences en débogage et dépannage."),
            ],
            "tm" => &[
                ("Approche orientée qualité",
                 "Engagement envers les plus hauts standards professionnels (ISTQB, standards internes Bosch)."),
                ("Résolution proactive de problèmes",
                 "Analyse systématique et persistante des causes profondes, recherche de solutions optimales ou de compromis."),
                ("Prototypes et frameworks",
                 "Conception et implémentation de frameworks de test internes (ex. Test.NET) pour l'automatisation des tests."),
                ("Stratégie de test réaliste",
                 "Alignement de la validation de l'environnement de test avec les délais de production des résultats de test lors de la planification."),
            ],
            "ca" => &[
                ("Persévérance",
                 "Une approche persistante et déterminée pour atteindre les objectifs."),
                ("Compréhension envers les autres",
                 "Empathie et ouverture envers les membres de la famille et de la communauté."),
                ("Humanité profonde",
                 "Respect des valeurs humaines et recherche d'une coexistence harmonieuse."),
                ("Sens du compromis et créativité",
                 "Pensée flexible et recherche de solutions créatives aux défis quotidiens."),
                ("Sens visuel, perception spatiale, sensibilité esthétique",
                 "Sensibilité à la beauté et aux formes, qui se reflète aussi dans les activités de loisir."),
            ],
            "mt" => &[
                ("Expérience dans le suivi des technologies de pointe",
                 "Mon professeur au lycée (László Marx, fils du physicien György Marx) a \
                 consciemment dirigé mon attention vers les technologies de pointe. Depuis, je suis \
                 l’évolution de l’informatique de manière consciente. Dès 1983, j’enseignais \
                 l’informatique au lycée Kaffka Margit. Basic/code machine Z80 pour le HT1080Z \
                 (l’équivalent hongrois du TRS80). Depuis 2011, je suis le secteur émergent de la \
                 fintech. J’ai alors décidé de suivre et diriger ce domaine en tant qu’ingénieur \
                 identifié par son nom, publiant principalement sous les noms ifinta et ifinta66."),
                ("Patience et empathie",
                 "Prise en compte du rythme d’apprentissage individuel et enseignement personnalisé."),
                ("Approche pratique",
                 "Transmission de connaissances applicables basées sur l’expérience réelle de projets."),
                ("Compétences en communication",
                 "Explication de concepts complexes de manière simple et compréhensible."),
            ],
            "ic" => &[
                ("Sensibilité, créativité et persévérance",
                 "Je suis réceptif aux problèmes et aux idées, je cherche des solutions créatives et je travaille avec persévérance vers mes objectifs."),
                ("Patience et empathie",
                 "Je trouve des moyens de comprendre les problèmes et les idées des autres, et en collaboration — ou seul — la solution prend forme."),
                ("Diplôme d'ingénieur, boîte à outils, approche pratique",
                 "Un diplôme d'ingénieur mécanique avec une expertise approfondie en électronique et informatique et une large connaissance des outils me permet de trouver des solutions pratiques à des problèmes complexes."),
                ("Compétences en communication",
                 "Aborder des concepts complexes de manière simple et compréhensible. Respecter le rôle de la documentation et connaître les besoins et erreurs de documentation des différentes cultures, les fusionner pour de meilleures solutions."),
                ("Maîtrise des techniques radicales et application pratique",
                 "Parfois, un problème ne peut être clairement esquissé qu'après avoir effacé le tableau. Pendant que quelqu'un s'occupe des détails, je pense aussi au nœud gordien."),
                ("Contexte culturel diversifié, perspectives multiples, travail d'équipe",
                 "Cultures orientales, Arts, Europe, États-Unis — expériences d'environnements très différents, indispensables pour trouver la nouveauté. Respect de la différence, basé sur une analyse approfondie de ce qui précède. Le nouveau est toujours différent. La question est seulement de savoir si différent signifie plus, et pourquoi."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Points faibles" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Un peu curieux :D ...", ""),
                // ("Je fais trop confiance à mes collègues, ...",
                //  "... parfois je remarque trop tard que quelqu'un ne remplit pas la tâche qu'il a acceptée, et \
                //  il est alors difficile de corriger. Cela ruine aussi l'esprit d'équipe. C'est pourquoi j'essaie \
                //  d'utiliser les outils de gestion de projet, comme une planification rigoureuse, l'application \
                //  systématique de la revue par les pairs et l'exigence de qualité et de précision sans favoritisme. \
                //  Ma nature libérale, ouverte d'esprit, sans préjugés, acceptant les faiblesses et capable de \
                //  trouver une compensation appropriée m'aide en cela."),
                // ("Je soutiens trop mes collègues.",
                //  "Certains en profitent, et cela me déstabilise. Pas bon. Dans ces cas-là, je sais demander et \
                //  accepter le soutien et les conseils de la direction supérieure. J'essaie d'éviter les outils \
                //  du micromanagement."),
            ],
            _ => &[
                ("Un peu curieux :D ...", ""),
                // ("Ma nature fondamentale sous le stress est de me bloquer",
                //  "Parmi les trois types de stress, je suis celui qui se bloque et ne peut même plus \
                //  réfléchir correctement sous la pression. J'ai essayé de changer cela et j'ai des \
                //  techniques pour éviter le stress : planification minutieuse et prévoyante, listes de \
                //  tâches, exercices de relaxation, pauses, vie rythmée, repas et repos réguliers — \
                //  mais chez moi, ces bases doivent être maintenues précisément ; la période où ce \
                //  fondement peut basculer ne doit pas dépasser 2 à 3 jours. Si c'est le cas, il me \
                //  faut environ un mois pour rétablir ma santé. Certaines personnes dans ma vie en ont \
                //  abusé, c'est pourquoi je le cachais, mais ces dernières années, j'ai commencé à \
                //  changer à cet égard. Je ne suis pas devenu le type assidu ; parfois je me permets \
                //  de réagir verbalement de manière agressive à la pression, et cela m'aide en quelques \
                //  minutes. Je me calme, et je peux baisser le ton et réfléchir à nouveau."),
                // ("Je suis embarrassé, parfois en colère, quand quelqu'un se moque de moi, ...",
                //  "... surtout quand je suis impuissant dans la situation, qui peut être humiliante. La bêtise \
                //  combinée à la malveillance peut me rendre très en colère. Je ressens la même chose quand un \
                //  plus fort fait cela à un plus faible, mais alors je ne ravale pas ma réaction — j'interviens, \
                //  parfois imprudemment, même face à un avantage de pouvoir. Ce n'est pas toujours juste, mais \
                //  je peux me regarder dans le miroir après."),
                // ("Je me mets en colère quand quelqu'un se moque de moi, ...",
                //  "... surtout quand je suis impuissant dans la situation, qui peut être humiliante. La bêtise \
                //  combinée à la malveillance peut me rendre très en colère. Je ressens la même chose quand un \
                //  plus fort fait cela à un plus faible, mais alors je ne ravale pas ma réaction — j'interviens, \
                //  parfois imprudemment, même face à un avantage de pouvoir. Ce n'est pas toujours juste, mais \
                //  je peux me regarder dans le miroir après."),
                // ("Je ne sais pas où est la limite en matière de qualité.",
                //  "J'en fais trop. J'essaie de planifier, de créer plusieurs versions et de développer par étapes \
                //  — avec des pauses, et je prends les retours très au sérieux, parfois trop :D Parfois j'abandonne \
                //  quelque chose pendant des années parce qu'un retour m'a découragé. J'ai beaucoup de fils dans ma \
                //  vie, je peux donc aussi insérer des pauses rationnellement et attendre le retour vraiment utile."),
                // ("Je crois que tout le monde sait ce que je sais.",
                //  "J'essaie d'expliquer les choses trop vite. Je m'emballe, et l'autre personne perd le fil \
                //  si elle ne signale pas à temps. Étant modérateur formé, j'essaie d'éviter cela, mais il peut \
                //  arriver que j'aille trop vite — les techniques apprises m'aident à l'éviter. Je pose aussi des \
                //  questions en retour et j'obtiens le feedback nécessaire pour avancer. Je peux ralentir patiemment, \
                //  en choisissant une approche que l'autre personne comprend. Et je m'arrête si nécessaire."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Loisirs" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Depuis mon enfance, je suis fasciné par le dessin, la peinture et la sculpture, et j'enseigne cela aussi à mes enfants)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Photographie", "gettyimages"),
            ("Peinture acrylique", "Miami"),
            ("Fabrication de céramiques", "Budapest / Londres"),
            ("Voyages, randonnées", ""),
            ("Astronomie", ""),
            ("Jardinage", ""),
            ("Gastronomie", ""),
            ("Domotique", ""),
            ("Siffler", "Ces dernières années, j'ai appris à siffler. Je le fais parfois. Désolé pour ça."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Ceci est une application PWA \u{2014} vous pouvez l\u{2019}enregistrer depuis votre navigateur sur l\u{2019}écran d\u{2019}accueil de votre téléphone comme une application native"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "Ce PDF a été créé avec cette application web. (c) 2006 Finta István et GitHub copilot cowork."
    }
}
