use super::UiI18n;

pub struct SpanishUi;

impl UiI18n for SpanishUi {
    fn tab_profile(&self) -> &'static str { "Perfil" }
    fn tab_filter(&self) -> &'static str { "Filtro" }
    fn tab_display(&self) -> &'static str { "Visualización" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "Ingeniero mecánico, robótica e informática" }
    fn profile_title(&self) -> &'static str { "Ingeniero de software" }
    fn profile_location(&self) -> &'static str { "Austria" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Habilidades técnicas" }
    fn section_countries(&self) -> &'static str { "Países" }
    fn section_languages(&self) -> &'static str { "Idiomas" }
    fn section_companies(&self) -> &'static str { "Empresas" }
    fn section_certificates(&self) -> &'static str { "Certificados" }
    fn filter_select_all(&self) -> &'static str { "Seleccionar todo" }
    fn filter_clear_all(&self) -> &'static str { "Borrar todo" }

    fn section_job_roles(&self) -> &'static str { "Puestos" }
    fn section_projects(&self) -> &'static str { "Proyectos" }
    fn section_tools(&self) -> &'static str { "Herramientas" }
    fn section_project_experience(&self) -> &'static str { "Experiencia en proyectos" }

    fn section_main_chars(&self) -> &'static str { "Mis principales características" }
    fn role_achievements_title(&self) -> &'static str { "Logros clave" }
    fn digital_skills_title(&self) -> &'static str { "Competencias digitales" }
    fn digital_skills_text(&self) -> &'static str {
        "Completas.\n\n\
         SO: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Herramientas de desarrollo, makefiles, compiladores (C, C#, C++, algo de Rust, ...), \
         intérpretes (Python, ...), editores de texto (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office y similares también), Navegadores, \
         Aplicaciones web, Proveedores de nube (Vultr, Oracle, ...)\n\
         Aplicaciones gráficas, OpenSCAD (diseño 3D), Eagle (diseño de circuitos), Gimp, \
         herramientas de captura de pantalla, herramientas de edición de fotos, ...\n\
         Conocimientos básicos de IA, conocimientos avanzados de DLT (Distributed Ledger \
         Technology), Stellar Network, contratos inteligentes, ... Desarrollo web básico, \
         HTML5, CSS, JavaScript, algo de React, algo de NodeJS, ...\n\n\
         Domino rápidamente aplicaciones, lenguajes de programación y sistemas operativos."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Framework de desarrollo de pruebas Test.NET",
             "Posteriormente vendido por Bosch a Vector."),
            ("Sincronización de la tarjeta de conmutación de lámparas SK24",
             "Sincronización en tiempo real de los procesos internos de la tarjeta de conmutación de lámparas de control de tráfico con las ondas sinusoidales de la red eléctrica."),
            ("Concepto Vortexledger",
             "Un concepto de libro mayor abierto y economía basado en el trueque."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Seleccione elementos en la pestaña Filtro para ver los detalles aquí." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (embebido)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Servidor)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Criptomonedas / Open Ledger",
            "multimedia" => "Programación multimedia",
            "system_design" => "Diseño de sistemas",
            "project_management" => "Gestión de proyectos",
            "test_management" => "Gestión de pruebas",
            "automated_testing" => "Pruebas automatizadas",
            "manual_testing" => "Pruebas manuales",
            "erp" => "Sistemas ERP",
            "administration" => "Administración de sistemas",
            "leading" => "Liderazgo",
            "auto_test_dev" => "Desarrollo de pruebas automatizadas",
            // Countries
            "hungary" => "Hungría",
            "germany" => "Alemania",
            "austria" => "Austria",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "Húngaro",
            "lang_german" => "Alemán",
            "lang_english" => "Inglés",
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
            "cert_diploma" => "Diploma universitario",
            "cert_pm" => "Certificado PM (PMCC)",
            "cert_sql" => "Fundamentos de bases de datos y SQL",
            "cert_js" => "Certificado JavaScript",
            "cert_ai" => "Programación con agentes de IA",
            "cert_driving" => "Técnica de conducción avanzada",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "Seminario ISTQB",
            "cert_presentation" => "Técnicas de presentación",
            "cert_access" => "MS Access 2003 (intermedio)",
            "cert_canoe" => "Fundamentos de CANoe",
            "cert_dotnet" => "Curso .NET, C#",
            "cert_moderation" => "Moderación — fundamentos",
            "cert_daf" => "Alemán como lengua extranjera",
            "cert_germanistik" => "Semestre internacional de verano en estudios germánicos",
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
            "jr_admin" => "Administrador",
            "jr_sw_dev" => "Desarrollador de software, Arquitecto",
            "jr_dept_head" => "Jefe de departamento, Arquitecto de Sistemas",
            "jr_tester" => "Probador",
            "jr_test_mgr" => "Responsable de pruebas",
            "jr_test_dev" => "Desarrollador de pruebas",
            "jr_project_mgr" => "Director de proyecto",
            "jr_tutor" => "Tutor privado",
                        "jr_idea_creator" => "Creador de ideas",
            "jr_investor" => "Inversor",
            "jr_trader" => "Trader",
            "jr_moderator" => "Moderador",
            // Projects (Sankey)
            "pj_labor" => "Laboratorio",
            "pj_erp_system" => "Sistema ERP",
            "pj_db_finance" => "Deutsche Bank Financiación de edificios",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Antilavado de dinero",
            "pj_junction" => "Herramienta de control de cruce",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Imagen médica",
            "pj_car_body" => "Computadora de carrocería de coche",
            "pj_dcdc" => "Convertidor DC/DC",
            "pj_erp_bosch" => "ERP / Planificación de recursos",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Computadora de carrocería de camión",
            "pj_test_tools" => "Mejora de herramientas de prueba",
            "pj_window_lifter" => "Elevalunas",
            "pj_contract" => "Contrato (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Tarjetas de clientes",
            "pj_e_billing" => "Facturación electrónica",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Recepción móvil de vehículos",
            "pj_supplier_inv" => "Control de facturas de proveedores",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Tutoría Open Ledger (húngaro)",
            "pj_ref2" => "Tutoría Crypto (inglés)",
                        "pj_phase1_genesis" => "Génesis de Bitcoin",
            "pj_phase2_altcoins" => "NXT, NEM y Horizon",
            "pj_phase3_iota" => "Era fundacional de IOTA",
            "pj_phase4_rwa" => "Curtly, Byteball y RWA",
            "pj_phase5_space" => "Génesis de Vortexledger",
            "pj_phase6_stellar" => "Stellar Soroban y ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Administración",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embebido",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/servidor",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Programación multimedia",
            "ex_system_design" => "Diseño de sistemas",
            "ex_project_mgmt" => "Gestión de proyectos",
            "ex_leading" => "Liderazgo",
            "ex_manual_test" => "Pruebas manuales",
            "ex_auto_testing" => "Pruebas automatizadas",
            "ex_auto_test_dev" => "Desarrollo de pruebas automatizadas",
            "ex_test_mgmt" => "Gestión de pruebas",
            // Main Characteristics
            "mc_strengths" => "Fortalezas",
            "mc_weaknesses" => "Debilidades",
            "mc_achievements" => "Logros clave",
            "mc_countries" => "Países",
            "mc_languages" => "Idiomas",
            "mc_certificates" => "Certificados",
            "mc_digital_skills" => "Competencias digitales",
            "mc_hobbies" => "Pasatiempos",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM Debugger",
            "tl_dspace" => "dSPACE Torre de pruebas",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Instrumentos Agilent",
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
                        "tl_digital_skills" => "Amplias competencias digitales",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Firmware de microcontrolador para sistemas de tráfico y ECUs automotrices",
            "c_win_gui" => "Aplicaciones de escritorio Windows en C",
            "cpp_win_gui" => "Aplicaciones GUI Windows en C++",
            "cpp_linux_server" => "Desarrollo de servidor Linux en C++",
            "csharp" => "C# (.NET) — herramientas de prueba, ERP, Prüfloader",
            "sql" => "Consultas de bases de datos, procedimientos almacenados",
            "rust" => "Rust + Dioxus + WebAssembly para aplicaciones web",
            "cryptocurrencies" => "DLT, criptomonedas, Stellar Network, conceptos de open ledger",
            "multimedia" => "Multimedia y presentaciones interactivas",
            "system_design" => "Arquitectura y diseño de sistemas para control de tráfico",
            "project_management" => "Dirección de equipos y gestión de proyectos",
            "test_management" => "Estrategia de pruebas, planificación e informes",
            "automated_testing" => "Desarrollo de pruebas HW/SW automatizadas",
            "manual_testing" => "Pruebas funcionales y de regresión",
            "erp" => "Sistemas de planificación de recursos empresariales",
            "administration" => "Administración de sistemas y redes",
            "leading" => "Vilati — dirección del departamento de desarrollo de software",
            "auto_test_dev" => "Bosch — desarrollo de herramientas de prueba automatizadas",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Freelancer",
            "lang_hungarian" => "Lengua materna",
            "lang_german" => "Era fluido, sin uso durante mucho tiempo",
            "lang_english" => "Conversación básica, literatura técnica, correo electrónico, chat",
            "mol" => "Administración del sistema de laboratorio",
            "bako" => "Administración del sistema ERP",
            "teamcom" => "Software multimedia financiero — Deutsche Bank, Citibank, C&L",
            "vilati" => "Control de cruces de tráfico, C embebido, dirección de departamento",
            "mediso" => "Procesamiento de imágenes médicas",
            "bosch" => "Desarrollo y prueba de ECU automotriz — Body Computers, elevalunas",
            "porsche" => "Sistemas de gestión de concesionarios — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — herramienta de prueba industrial en C#",
            "bitnok" => "Gestión de proyecto blockchain — VortexLedger",
            "telekom" => "GIS / GeoRoute administración",
            "freelancer" => "Trabajos de referencia freelance — superprof.hu, superprof.com",
                        "vortexledger" => "Banco Central Distribuido — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Título universitario de ingeniería",
            "cert_pm" => "Certificado de gestión de proyectos — PMCC",
            "cert_sql" => "Curso de fundamentos de bases de datos y SQL",
            "cert_js" => "Certificado de desarrollo JavaScript",
            "cert_ai" => "Curso de programación con agentes de IA",
            "cert_driving" => "Técnica de conducción avanzada para la seguridad",
            "cert_scrum" => "Scrum — curso interno PORSCHE",
            "cert_istqb" => "Seminario ISTQB — curso interno Bosch",
            "cert_presentation" => "Técnicas de presentación — curso Develor",
            "cert_access" => "MS Access 2003 (intermedio) — Controll Training",
            "cert_canoe" => "Fundamentos de CANoe — VECTOR",
            "cert_dotnet" => "Curso .NET, C# — BME",
            "cert_moderation" => "Moderación — fundamentos — Bosch interno",
            "cert_daf" => "Alemán como lengua extranjera — Universidad Friedrich Schiller Jena (beca TEMPUS)",
            "cert_germanistik" => "Semestre internacional de verano en estudios germánicos — FSU Jena",
            // Workplace hints
            "wk_mol" => "Administración del sistema de laboratorio",
            "wk_bako" => "Administración del sistema ERP",
            "wk_teamcom" => "Software multimedia financiero — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Control de cruces de tráfico, C embebido, dirección de departamento",
            "wk_mediso" => "Procesamiento de imágenes médicas",
            "wk_bosch" => "Desarrollo y prueba de ECU automotriz — Body Computers, elevalunas",
            "wk_porsche" => "Sistemas de gestión de concesionarios — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — herramienta de prueba industrial en C#",
            "wk_bitnok" => "Gestión de proyecto blockchain — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute administración",
            "wk_freelancer" => "Trabajos de referencia freelance",
                        "wk_vortexledger" => "Banco Central Distribuido — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Computadora de carrocería de camión, herramientas de prueba",
            "jr_test_dev" => "Bosch — Elevalunas, Computadora de carrocería de camión",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Freelancer — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — sistema de laboratorio",
            "pj_erp_system" => "Bäko-Hungaria — planificación de recursos empresariales",
            "pj_db_finance" => "Teamcom — Deutsche Bank financiación de edificios",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — editor multimedia",
            "pj_citibank" => "Teamcom — antilavado de dinero",
            "pj_junction" => "Vilati — control de cruce de tráfico",
            "pj_btc5000" => "Vilati — controlador de tráfico",
            "pj_sk24" => "Vilati — tarjeta de conmutación de lámparas, sincronización en tiempo real",
            "pj_ocit" => "Vilati — dirección de departamento, estándar OCIT",
            "pj_debrecen" => "Vilati — dirección de departamento, proyecto Debrecen",
            "pj_medical" => "Mediso — procesamiento de imágenes médicas",
            "pj_car_body" => "Bosch — computadora de carrocería de coche, C embebido",
            "pj_dcdc" => "Bosch — convertidor DC/DC, C embebido",
            "pj_erp_bosch" => "Bosch — planificación de recursos, C#",
            "pj_test_designer" => "Bosch — herramienta de diseño de pruebas, C#",
            "pj_test_net" => "Bosch — framework de desarrollo de pruebas, C#",
            "pj_truck_body" => "Bosch — computadora de carrocería de camión, gestión de pruebas",
            "pj_test_tools" => "Bosch — mejora de herramientas de prueba",
            "pj_window_lifter" => "Bosch — elevalunas, pruebas automatizadas",
            "pj_contract" => "Porsche — gestión de contratos, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/servidor",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — tarjetas de clientes, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — facturación electrónica, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/servidor",
            "pj_mobil_car" => "Porsche — recepción móvil de vehículos, C++ linux/servidor",
            "pj_supplier_inv" => "Porsche — facturas de proveedores, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — herramienta de prueba industrial, C#",
            "pj_vortexledger" => "Bitnök — libro mayor abierto blockchain",
            "pj_georoute" => "Telekom — administración GIS/GeoRoute",
            "pj_ref1" => "Freelancer — tutor privado húngaro — https://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Freelancer — tutor privado en América — https://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — descubrimiento de Bitcoin, crítica al PoW de Greencoin, minería https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (experimento notarial blockchain estonio)",
            "pj_phase3_iota" => "Bitnök — miembro fundador de IOTA Foundation, pago M2M, DAG",
            "pj_phase4_rwa" => "Bitnök — blockchain corta Curtly, tokens RWA Byteball EMERALD y CHARM",
            "pj_phase5_space" => "Vortexledger — concepto Vortexledger, 3+D, NASA Titan, vida en Venus, Cinturón de Kuiper",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, token de utilidad ZSOZSO, moneda distribuida CYBERFORINT https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — aplicaciones de escritorio Windows",
            "ex_c_embedded" => "Vilati, Bosch — firmware de microcontrolador",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ servidor Linux",
            "ex_csharp" => "Bosch, Sigmatek — aplicaciones .NET",
            "ex_sql" => "Porsche — bases de datos, procedimientos almacenados",
            "ex_multimedia" => "Teamcom — presentaciones financieras interactivas",
            "ex_system_design" => "Vilati — diseño de sistemas de control de tráfico",
            "ex_project_mgmt" => "Vilati, Bitnök — gestión de proyectos",
            "ex_leading" => "Vilati — dirección del departamento de desarrollo de software",
            "ex_manual_test" => "Bosch, Porsche — pruebas funcionales y de regresión",
            "ex_auto_testing" => "Bosch — pruebas HW/SW automatizadas",
            "ex_auto_test_dev" => "Bosch — desarrollo de herramientas de prueba automatizadas",
            "ex_test_mgmt" => "Bosch — estrategia de pruebas, planificación e informes",
            // Main Characteristics hints
            "mc_strengths" => "Experiencia, liderazgo y resolución de problemas",
            "mc_weaknesses" => "Gestión del estrés y límites personales",
            "mc_achievements" => "Test.NET, sincronización SK24, Vortexledger",
            "mc_countries" => "Hungría, Alemania, Austria, Florida (US)",
            "mc_languages" => "Húngaro, alemán, inglés",
            "mc_certificates" => "Diploma, PM, SQL, JavaScript, IA, conducción",
            "mc_digital_skills" => "Competencias digitales completas",
            "mc_hobbies" => "Fotografía, pintura, cerámica, viajes y más",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — documentación, planificación",
            "tl_clearcase" => "Bosch — control de versiones",
            "tl_clearquest" => "Bosch — seguimiento de errores",
            "tl_doors" => "Bosch — gestión de requisitos",
            "tl_isystem" => "Bosch — depuración de microcontrolador",
            "tl_dspace" => "Bosch — pruebas HiL",
            "tl_ni_teststand" => "Bosch — pruebas automatizadas",
            "tl_ni_cvi" => "Bosch — pruebas semiautomáticas",
            "tl_agilent" => "Bosch — instrumentos para prueba de elevalunas",
            "tl_opentest" => "Bosch — herramienta de prueba automatizada (ahora Vector)",
            "tl_authors_dream" => "Teamcom — editor multimedia",
            "tl_authorware" => "Teamcom — Citibank multimedia",
            "tl_python" => "Bosch — scripts TestDesigner",
            "tl_snow" => "Telekom — gestión de tickets ITSM",
            "tl_keil" => "Vilati — compilador de microcontrolador C167",
            "tl_cosmic" => "Bosch — compilador de microcontrolador automotriz",
            "tl_gnu_cc" => "Vilati — firmware OCIT bajo Linux",
            "tl_tornado" => "Vilati — desarrollo en tiempo real VxWorks",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — programación de controladores industriales",
            "tl_node_js" => "Bitnök — herramientas de libro mayor abierto",
                        "tl_digital_skills" => "Bitnök, Vortexledger — amplias competencias digitales en blockchain y economía",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "Generar PDF" }
    fn btn_export(&self) -> &'static str { "Exportar textos" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} De aquí en adelante, los elementos marcados filtran el contenido de la pestaña Visualización. Si cambia la selección de empresa, las casillas de verificación de abajo se borrarán automáticamente." }

    fn weaknesses_modal_text(&self) -> &'static str { "Si te ha picado la curiosidad por saber más sobre mí, espero una invitación para que podamos conversar. Muchos podrían aprovecharse de mis debilidades, por eso prefiero no compartirlas públicamente. Sé bien cómo cubrir y gestionar estas debilidades. Soy PM y moderador capacitado." }

    fn role_section_label(&self) -> &'static str { "Rol" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Arquitecto Senior de Ledger Abierto",
            "szm" => "Ingeniero de software",
            "tm" => "Responsable de pruebas",
            "ca" => "Padre de familia",
            "mt" => "Tutor privado",
            "ic" => "Creador de ideas / Musa",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Arquitecto Senior de Ledger Abierto",
            "szm" => "Ingeniero de software",
            "tm" => "Responsable de pruebas",
            "ca" => "Padre de familia",
            "mt" => "Tutor privado",
            "ic" => "Creador de ideas / Musa",
            _ => "Ingeniero de software",
        }
    }
    fn role_target_title(&self) -> &'static str { "Objetivo" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "Como ingeniero de software experimentado, mi objetivo es aprovechar mi \
                amplia experiencia en gestión de productos y procesos en un rol de Product \
                Owner. Busco mejorar la experiencia del usuario mediante el análisis de \
                comentarios de clientes, prácticas de desarrollo ágil y pensamiento sistémico.",
            "szm" => "Como ingeniero de software experimentado con más de una década de \
                experiencia industrial (especialmente en C, C#, C++, SQL, sistemas embebidos), \
                quiero aplicar mis conocimientos y habilidades innovadoras de resolución de \
                problemas. Mi objetivo es contribuir al éxito económico de mi empleador \
                desarrollando soluciones de software de alta calidad mientras amplío \
                continuamente mi experiencia en nuevas \
                tecnologías.",
            "tm" => "Con décadas de experiencia en desarrollo de software, tengo una amplia \
                experiencia en gestión de pruebas en sistemas complejos. Mi experiencia \
                abarca la planificación, gestión y automatización de procesos de prueba, \
                así como el aseguramiento de la calidad. Domino las metodologías de pruebas \
                manuales y automatizadas.",
            "ca" => "Salvar nuestro planeta para las generaciones futuras, para que \
                ellos también tengan la oportunidad de vivir una vida exitosa y admirar \
                y explorar la naturaleza y los universos - nuestra realidad. Para ello utilizo todas las \
                herramientas disponibles, ya sea innovación tecnológica, activismo \
                político o cooperación comunitaria. Es importante transmitir nuestros \
                valores a mis hijos.",
            "mt" => "Vengo de una familia de docentes. Mi abuelo, István Finta, estaba encargado \
                de la inspección escolar en Marosvásárhely (Târgu Mureș) y enseñaba en Kisbárkány \
                y Balatonakarattya — su memoria se honra en Kisbárkány hasta el día de hoy. Mi \
                padre, István László Finta, era maestro orfebre y también profesor. Le enseñó la \
                orfebrería a mi madre, y a veces me sentaba en su regazo para que observara su \
                trabajo — podía incluso soldar o usar la prensa, ya desde muy pequeño. La alfarería \
                y la pintura acrílica se convirtieron en mis hobbies gracias a la destreza heredada \
                de mis padres y transmitida a mis hijos. Cuando aprendí a leer, leí las notas \
                universitarias de mi tía Ági sobre algoritmos, disfruté las posibilidades ocultas \
                en los algoritmos, y esto sentó las bases de mi futura profesión. Aprendí lo \
                importante que es transmitir el conocimiento, y también cómo aprenderlo con \
                motivación. Antes de Florida, decidí utilizar mi experiencia y conocimientos \
                adquiridos en el campo de las criptomonedas también en la enseñanza, para \
                introducir a otros en los maravillosos e imponentes secretos de este mundo.",
            "ic" => "Algunos me consideran demasiado sensible, otros demasiado inteligente, porque soy \
                realmente perceptivo — no solo ante mis propios problemas e ideas, sino también ante los \
                de los demás. Cuando algo me atrapa así, comienza a correr un hilo dentro de mí que busca \
                la verdadera causa, y comienzo involuntariamente a observar el mundo también a través de \
                ese hilo. Más tarde, tal análisis suele dar frutos, a veces décadas después. En la \
                universidad aprendí métodos que multiplican estas capacidades con técnicas como la \
                moderación, la lluvia de ideas, el AMFE, ... y también tengo mis propias técnicas.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Fortalezas" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Gestión de productos y procesos",
                 "Experiencia en el desarrollo, soporte y optimización de diversos sistemas bancarios y automotrices."),
                ("Pensamiento analítico",
                 "Resolución de tareas complejas de programación a nivel de software y hardware."),
                ("Precisión y atención al detalle",
                 "Trabajo meticuloso y documentación precisa."),
                ("Colaboración y comunicación",
                 "Experiencia en la dirección de equipos de desarrollo y cooperación con departamentos transversales."),
                ("Entorno ágil",
                 "Conocimiento de canales digitales y entornos de desarrollo ágil."),
            ],
            "szm" => &[
                ("Desarrollo y pruebas de software",
                 "Amplia experiencia con C, C++, C# incluyendo sincronización de sistemas en tiempo real y desarrollo de frameworks de pruebas automatizadas."),
                ("Pensamiento sistémico",
                 "Formación en ingeniería mecánica que apoya la programación a nivel de hardware y la comprensión de sistemas mecatrónicos complejos."),
                ("Gestión de proyectos y liderazgo",
                 "Dirección de departamentos de desarrollo de software, coordinación de pruebas de sistema, metodologías Scrum e ISTQB."),
                ("Diversidad tecnológica",
                 "Dominio de Linux, Windows, SQL, desarrollo web y conceptos DLT."),
                ("Resolución de problemas",
                 "Aprendizaje rápido con excelentes habilidades de depuración y solución de problemas."),
            ],
            "tm" => &[
                ("Enfoque orientado a la calidad",
                 "Compromiso con los más altos estándares profesionales (ISTQB, estándares internos de Bosch)."),
                ("Resolución proactiva de problemas",
                 "Análisis sistemático y persistente de causas raíz, búsqueda de soluciones óptimas o compromisos."),
                ("Prototipos y frameworks",
                 "Diseño e implementación de frameworks de prueba internos (p. ej. Test.NET) para la automatización de pruebas."),
                ("Estrategia de pruebas realista",
                 "Alineación de la validación del entorno de pruebas con los plazos de producción de resultados de prueba durante la planificación."),
            ],
            "ca" => &[
                ("Perseverancia",
                 "Un enfoque persistente y decidido para alcanzar los objetivos."),
                ("Comprensión hacia los demás",
                 "Empatía y apertura hacia los miembros de la familia y la comunidad."),
                ("Humanidad profunda",
                 "Respeto por los valores humanos y búsqueda de una coexistencia armoniosa."),
                ("Disposición al compromiso y creatividad",
                 "Pensamiento flexible y búsqueda de soluciones creativas para los desafíos cotidianos."),
                ("Sentido visual, percepción espacial, sensibilidad estética",
                 "Sensibilidad por la belleza y las formas, que también se refleja en las actividades de ocio."),
            ],
            "mt" => &[
                ("Experiencia en el seguimiento de tecnologías de vanguardia",
                 "Mi profesor del instituto (László Marx, hijo del físico György Marx) dirigió \
                 conscientemente mi atención hacia las tecnologías de vanguardia. Desde entonces, \
                 sigo la evolución de la informática de forma consciente. Ya en 1983 enseñaba \
                 informática en el instituto Kaffka Margit. Basic/código máquina Z80 para el \
                 HT1080Z (el equivalente húngaro del TRS80). Desde 2011 sigo el sector emergente \
                 de fintech. Entonces decidí seguir y liderar este tema como ingeniero identificado \
                 por su nombre, publicando principalmente bajo los nombres ifinta e ifinta66."),
                ("Paciencia y empatía",
                 "Consideración del ritmo de aprendizaje individual e instrucción personalizada."),
                ("Enfoque práctico",
                 "Transferencia de conocimiento aplicable basado en experiencia real de proyectos."),
                ("Habilidades de comunicación",
                 "Explicación de conceptos complejos de manera sencilla y comprensible."),
            ],
            "ic" => &[
                ("Sensibilidad, creatividad y perseverancia",
                 "Soy perceptivo ante los problemas e ideas, busco soluciones creativas y trabajo con perseverancia hacia mis objetivos."),
                ("Paciencia y empatía",
                 "Encuentro formas de comprender los problemas e ideas de otros, y en colaboración — o solo — la solución toma forma."),
                ("Título de ingeniería, conjunto de herramientas, enfoque práctico",
                 "Un título en ingeniería mecánica con profundo conocimiento en electrónica e informática y amplio conocimiento de herramientas me permite encontrar soluciones prácticas a problemas complejos."),
                ("Habilidades de comunicación",
                 "Abordar conceptos complejos de manera simple y comprensible. Respetar el papel de la documentación y conocer las necesidades y errores de documentación de diferentes culturas."),
                ("Familiaridad con técnicas radicales y aplicación práctica",
                 "A veces un problema solo se puede esbozar claramente después de borrar la pizarra. Mientras alguien lucha con los detalles, yo también pienso en el nudo gordiano."),
                ("Trasfondo cultural diverso, múltiples perspectivas, trabajo en equipo",
                 "Culturas orientales, Artes, Europa, EE.UU. — experiencias de entornos muy diferentes, indispensables para encontrar la novedad. Respeto por la diferencia, basado en un análisis profundo de lo anterior."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Debilidades" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Un poco curioso :D ...", ""),
                // ("Confío demasiado en los colegas, ...",
                //  "... a veces noto demasiado tarde que alguien no cumple con la tarea comprometida, y entonces \
                //  es difícil corregir. Esto también arruina el espíritu de equipo. Por eso intento usar herramientas \
                //  de gestión de proyectos, como la planificación exhaustiva, la aplicación de revisión por pares en \
                //  todas partes y la exigencia de calidad y precisión sin favoritismos. Mi naturaleza liberal, \
                //  abierta, sin prejuicios, que acepta debilidades y es capaz de encontrar compensación adecuada, \
                //  me ayuda en esto."),
                // ("Apoyo demasiado a mis colegas.",
                //  "Algunos suelen aprovecharse de esto, y eso me desestabiliza. No es bueno. En tales casos sé \
                //  buscar y aceptar el apoyo y consejo de la dirección superior. Intento evitar el conjunto de \
                //  herramientas del micromanagement."),
            ],
            _ => &[
                ("Un poco curioso :D ...", ""),
                // ("Mi naturaleza básica bajo estrés es bloquearme",
                //  "De los tres tipos de estrés, soy el que se bloquea y no puede ni siquiera pensar \
                //  correctamente cuando lo presionan. He intentado cambiar esto y tengo técnicas para \
                //  evitar el estrés: planificación minuciosa y previsora, listas de tareas, ejercicios \
                //  de relajación, descansos, vida rítmica, comidas y descanso regulares — pero en mi \
                //  caso deben mantenerse con precisión; el período en que esta base puede derrumbarse \
                //  no debe superar los 2–3 días. Si se supera, necesito aproximadamente un mes para \
                //  restaurar mi salud. Algunas personas en mi vida han abusado de esto, por lo que lo \
                //  ocultaba, pero en los últimos años he comenzado a cambiar al respecto. No me he \
                //  convertido en el tipo diligente; ocasionalmente me permito reaccionar verbalmente \
                //  de manera agresiva a la presión, y eso ayuda en unos minutos. Me calmo y puedo \
                //  bajar el tono y pensar de nuevo."),
                // ("Me avergüenzo, a veces me enfado, cuando alguien se ríe de mí, ...",
                //  "... especialmente cuando soy impotente en la situación, que puede ser humillante. La estupidez \
                //  combinada con la maldad puede enfurecerme mucho. Siento lo mismo cuando alguien más fuerte le \
                //  hace esto a alguien más débil, pero entonces no me trago mi reacción — intervengo, a veces \
                //  imprudentemente, incluso contra una ventaja de poder. No siempre es correcto, pero después \
                //  puedo mirarme al espejo."),
                // ("Me enfado cuando alguien se ríe de mí, ...",
                //  "... especialmente cuando soy impotente en la situación, que puede ser humillante. La estupidez \
                //  combinada con la maldad puede enfurecerme mucho. Siento lo mismo cuando alguien más fuerte le \
                //  hace esto a alguien más débil, pero entonces no me trago mi reacción — intervengo, a veces \
                //  imprudentemente, incluso contra una ventaja de poder. No siempre es correcto, pero después \
                //  puedo mirarme al espejo."),
                // ("No sé dónde está el límite en calidad.",
                //  "Me excedo. Intento planificar, crear múltiples versiones y desarrollar por pasos — con pausas, \
                //  y tomo la retroalimentación muy en serio, a veces demasiado :D A veces abandono algo durante \
                //  años porque la retroalimentación me desalentó. Tengo muchos hilos en mi vida, así que también \
                //  puedo insertar pausas racionalmente y esperar la retroalimentación verdaderamente útil."),
                // ("Creo que todos saben lo que yo sé.",
                //  "Intento explicar las cosas demasiado rápido. Me acelero, y la otra persona pierde el hilo si \
                //  no señala a tiempo. Como soy moderador formado, intento evitar esto, pero a veces puede ocurrir \
                //  que avanzo demasiado rápido — las técnicas aprendidas me ayudan a evitarlo. También pregunto \
                //  de vuelta y obtengo la retroalimentación necesaria para continuar. Puedo reducir la velocidad \
                //  pacientemente, eligiendo un enfoque que la otra persona entienda. Y me detengo si es necesario."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Pasatiempos" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Desde mi infancia me fascina el dibujo, la pintura y la escultura, y también enseño esto a mis hijos)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fotografía", "gettyimages"),
            ("Pintura acrílica", "Miami"),
            ("Fabricación de cerámicas", "Budapest / Londres"),
            ("Viajes, senderismo", ""),
            ("Astronomía", ""),
            ("Jardinería", ""),
            ("Gastronomía", ""),
            ("Domótica", ""),
            ("Silbar", "En los últimos años aprendí a silbar. A veces lo hago. Disculpas por ello."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Esta es una aplicación PWA \u{2014} puede guardarla desde su navegador en la pantalla de inicio de su teléfono como si fuera una aplicación nativa"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "Este PDF fue creado con esta aplicación web. (c) 2006 Finta István y GitHub copilot cowork."
    }
}
