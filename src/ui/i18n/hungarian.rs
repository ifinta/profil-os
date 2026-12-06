use super::UiI18n;

pub struct HungarianUi;

impl UiI18n for HungarianUi {
    fn tab_profile(&self) -> &'static str { "Profil" }
    fn tab_filter(&self) -> &'static str { "Szűrő" }
    fn tab_display(&self) -> &'static str { "Megjelenítés" }

    fn profile_name(&self) -> &'static str { "Finta István" }
    fn profile_subtitle(&self) -> &'static str { "okl. gépészmérnök, robotinformatikus" }
    fn profile_title(&self) -> &'static str { "Szoftvermérnök" }
    fn profile_location(&self) -> &'static str { "Ausztria" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Technikai ismeretek" }
    fn section_countries(&self) -> &'static str { "Országok" }
    fn section_languages(&self) -> &'static str { "Nyelvtudás" }
    fn section_companies(&self) -> &'static str { "Cégek" }
    fn section_certificates(&self) -> &'static str { "Bizonyítványok" }
    fn filter_select_all(&self) -> &'static str { "Összes kijelölése" }
    fn filter_clear_all(&self) -> &'static str { "Összes törlése" }

    fn section_job_roles(&self) -> &'static str { "Munkakörök" }
    fn section_projects(&self) -> &'static str { "Projektek" }
    fn section_tools(&self) -> &'static str { "Eszközök" }
    fn section_project_experience(&self) -> &'static str { "Projektek – részletezve" }

    fn section_main_chars(&self) -> &'static str { "Főbb jellemzőim" }
    fn role_achievements_title(&self) -> &'static str { "Főbb eredmények" }
    fn digital_skills_title(&self) -> &'static str { "Digitális ismeretek" }
    fn digital_skills_text(&self) -> &'static str {
        "Széleskörű.\n\n\
         OS: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Developer tools, makefiles, compilers (C, C#, C++, kis Rust, ...), interpreters \
         (Python, ...), text editors (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (Libre Office és hasonlóak szintén), Böngészők, Web \
         alkalmazások, Cloud providerek (Vultr, Oracle, ...)\n\
         Grafikus alkalmazások, OpenSCAD (3D tervező), Eagle (áramkör tervező), Gimp, \
         Screenshot készítő programok, fotómanipuláló programok, ...\n\
         Alap AI ismeretek, Magasszintű DLT (Distributed Ledger Technologie) ismeretek, \
         Stellar Network, smart contracts, ... Alap webfejlesztő ismeretek, HTML5, CSS, \
         JavaScript, kis React, kis NodeJS, ...\n\n\
         Gyorsan elsajátítok alkalmazásokat, programnyelveket, operációs rendszereket."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NET tesztfejlesztő-framework",
             "Azóta a Bosch értékesítette a Vector-nak."),
            ("SK24 lámpakapcsolókártya szinkronizációja",
             "A közlekedésirányítási lámpakapcsolókártya belső folyamatainak real time szinkronizációja az elektromos hálózat szinusz-hullámaihoz."),
            ("Vortexledger koncepció",
             "Cserekereskedelemre alapuló open ledger és gazdaság koncepciója."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Válassz elemeket a Szűrő fülön a részletek megtekintéséhez." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "C (beágyazott)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Szerver)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Nyitott főkönyvek (DLT)",
            "multimedia" => "Multimédia-programozás",
            "system_design" => "Rendszertervezés",
            "project_management" => "Projektmenedzsment",
            "test_management" => "Tesztmenedzsment",
            "automated_testing" => "Automatizált tesztelés",
            "manual_testing" => "Kézi tesztelés",
            "erp" => "ERP rendszerek",
            "administration" => "Rendszeradminisztráció",
            "leading" => "Vezetés",
            "auto_test_dev" => "Automatizált-teszt fejlesztés",
            "hungary" => "Magyarország",
            "germany" => "Németország",
            "austria" => "Ausztria",
            "usa" => "Florida, US",
            "lang_hungarian" => "Magyar",
            "lang_german" => "Német",
            "lang_english" => "Angol",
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
            "freelancer" => "Szabadúszó (2024–2025)",
            "vortexledger" => "Vortexledger (2018–)",
            "cert_diploma" => "Egyetemi diploma",
            "cert_pm" => "PM bizonyítvány (PMCC)",
            "cert_sql" => "Adatbázis és SQL alapismeretek",
            "cert_js" => "JavaScript bizonyítvány",
            "cert_ai" => "Programozás AI ügynökökkel",
            "cert_driving" => "Vezetéstechnikai tanfolyam",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQB szeminárium",
            "cert_presentation" => "Prezentációs technikák",
            "cert_access" => "MS Access 2003 (középhaladó)",
            "cert_canoe" => "CANoe alapok",
            "cert_dotnet" => ".NET, C# tanfolyam",
            "cert_moderation" => "Moderáció – alapok",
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
            "wk_freelancer" => "Szabadúszó (2024–2025)",
            "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "Adminisztrátor",
            "jr_sw_dev" => "Szoftverfejlesztő, -építész",
            "jr_dept_head" => "Részlegvezető, Rendszerépítész",
            "jr_tester" => "Teszter",
            "jr_test_mgr" => "Tesztmenedzser",
            "jr_test_dev" => "Tesztfejlesztő",
            "jr_project_mgr" => "Termékgazda",
            "jr_tutor" => "Magántanár",
            "jr_idea_creator" => "Ötletgazda",
            "jr_investor" => "Befektető",
            "jr_trader" => "Kereskedő",
            "jr_moderator" => "Moderátor",
            // Projects (Sankey)
            "pj_labor" => "Labor",
            "pj_erp_system" => "ERP-Rendszer",
            "pj_db_finance" => "Deutsche Bank Építésfinanszírozás",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank Pénzmosás elleni védekezés",
            "pj_junction" => "Csomópont ellenőrzés",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Orvosi képfeldolgozás",
            "pj_car_body" => "Személyautó Body Computer",
            "pj_dcdc" => "DC/DC átalakító",
            "pj_erp_bosch" => "Erőforrásgazdálkodás",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Kamion Body Computer",
            "pj_test_tools" => "Teszt eszközök feljavítása",
            "pj_window_lifter" => "Ablakemelő",
            "pj_contract" => "Szerződés (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Ügyfélkártyák",
            "pj_e_billing" => "Elektronikus számlázás",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Mobil-Autóátvétel",
            "pj_supplier_inv" => "Szállító számlák ellenőrzése",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Nyitott főkönyvek oktatás (magyar)",
            "pj_ref2" => "Kriptovaluta oktatás (angol)",
            "pj_phase1_genesis" => "Bitcoin Genesis",
            "pj_phase2_altcoins" => "NXT, NEM és Horizon",
            "pj_phase3_iota" => "IOTA alapítás",
            "pj_phase4_rwa" => "Curtly, Byteball és RWA",
            "pj_phase5_space" => "Vortexledger Genesis",
            "pj_phase6_stellar" => "Stellar Soroban és ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Adminisztrálás",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C embedded",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/server",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Multimédia-programozás",
            "ex_system_design" => "Rendszertervezés (System-Design)",
            "ex_project_mgmt" => "Projektmenedzsment",
            "ex_leading" => "Vezetés",
            "ex_manual_test" => "Kézi tesztelés",
            "ex_auto_testing" => "Automatizált tesztelés",
            "ex_auto_test_dev" => "Automatizált-teszt fejlesztés",
            "ex_test_mgmt" => "Tesztmenedzsment",
            // Main Characteristics
            "mc_strengths" => "Erősségek",
            "mc_weaknesses" => "Gyengéim",
            "mc_achievements" => "Főbb eredmények",
            "mc_countries" => "Országok",
            "mc_languages" => "Nyelvtudás",
            "mc_certificates" => "Bizonyítványok",
            "mc_digital_skills" => "Digitális ismeretek",
            "mc_hobbies" => "Hobbik",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office (Excel, Word, Access)",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEM debugger",
            "tl_dspace" => "dSPACE teszttorony",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Agilent mérőműszerek",
            "tl_opentest" => "OpenTest (Bosch/Vector)",
            "tl_authors_dream" => "Author's Dream",
            "tl_authorware" => "Macromedia Authorware",
            "tl_python" => "Python",
            "tl_snow" => "ServiceNow (SNOW)",
            "tl_keil" => "Keil fordító",
            "tl_cosmic" => "Cosmic C fordító",
            "tl_gnu_cc" => "GNU C/C++ eszközkészlet",
            "tl_tornado" => "Wind River Tornado IDE",
            "tl_java_sdk" => "Sun Java SDK",
            "tl_structured_text" => "Structured Text / LASAL",
            "tl_node_js" => "Node.js",
            "tl_digital_skills" => "Széleskörű digitális ismeretek",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Mikrokontroller firmware forgalmi rendszerekhez és autóipari ECU-khoz",
            "c_win_gui" => "Windows asztali alkalmazások C-ben",
            "cpp_win_gui" => "Windows GUI alkalmazások C++-ban",
            "cpp_linux_server" => "Linux szerver-oldali fejlesztés C++-ban",
            "csharp" => "C# (.NET) — teszteszközök, ERP, Prüfloader",
            "sql" => "Adatbázis-lekérdezések, tárolt eljárások",
            "rust" => "Rust + Dioxus + WebAssembly webes alkalmazásokhoz",
            "cryptocurrencies" => "DLT, kriptovaluták, Stellar Network, open ledger koncepciók",
            "multimedia" => "Multimédia és interaktív prezentációk",
            "system_design" => "Architektúra és rendszertervezés forgalomirányításhoz",
            "project_management" => "Csapatok vezetése és projektek menedzselése",
            "test_management" => "Tesztstratégia, tervezés és jelentéskészítés",
            "automated_testing" => "Automatizált HW/SW tesztfejlesztés",
            "manual_testing" => "Funkcionális és regressziós tesztelés",
            "erp" => "Vállalatirányítási rendszerek",
            "administration" => "Rendszer- és hálózat-adminisztráció",
            "leading" => "Vilati — szoftverfejlesztő részleg vezetése",
            "auto_test_dev" => "Bosch — automatizált teszteszközök fejlesztése",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Szabadúszó",
            "lang_hungarian" => "Anyanyelv",
            "lang_german" => "Tárgyalóképes volt, rég használtam",
            "lang_english" => "Alap társalgás, szakirodalom ismerete, e-mail, chat",
            "mol" => "Laborrendszer adminisztrálása",
            "bako" => "ERP rendszer adminisztrálása",
            "teamcom" => "Pénzügyi multimédia szoftver — Deutsche Bank, Citibank, C&L",
            "vilati" => "Forgalmi csomópontvezérlés, beágyazott C, részlegvezetés",
            "mediso" => "Orvosi képfeldolgozás",
            "bosch" => "Autóipari ECU fejlesztés és teszt — Body Computer, ablakemelő",
            "porsche" => "Kereskedésmenedzsment rendszerek — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — ipari teszteszköz C#-ban",
            "bitnok" => "Blockchain projektmenedzsment — VortexLedger",
            "telekom" => "GIS / GeoRoute adminisztráció",
            "freelancer" => "Szabadúszó referenciamunkák — superprof.hu, superprof.com",
            "vortexledger" => "Elosztott Központi Bank — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Mérnöki egyetemi diploma",
            "cert_pm" => "Projektmenedzsment bizonyítvány — PMCC",
            "cert_sql" => "Adatbázis és SQL alapismeretek tanfolyam",
            "cert_js" => "JavaScript fejlesztői bizonyítvány",
            "cert_ai" => "Programozás AI ügynökökkel tanfolyam",
            "cert_driving" => "Haladó vezetéstechnika a biztonságért",
            "cert_scrum" => "Scrum — PORSCHE belső tanfolyam",
            "cert_istqb" => "ISTQB szeminárium — Bosch belső tanfolyam",
            "cert_presentation" => "Prezentációs technikák — Develor tanfolyam",
            "cert_access" => "MS Access 2003 (középhaladó) — Controll Training",
            "cert_canoe" => "CANoe alapok — VECTOR",
            "cert_dotnet" => ".NET, C# tanfolyam — BME",
            "cert_moderation" => "Moderáció – alapok — Bosch belső",
            "cert_daf" => "Deutsch als Fremdsprache — Friedrich Schiller Universität Jena (TEMPUS ösztöndíj)",
            "cert_germanistik" => "Internat. Sommersemester für Germanistik — FSU Jena (Nemzetközi németnyelvi nyári tábor)",
            // Workplace hints
            "wk_mol" => "Laborrendszer adminisztrálása",
            "wk_bako" => "ERP rendszer adminisztrálása",
            "wk_teamcom" => "Pénzügyi multimédia szoftver — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Forgalmi csomópontvezérlés, beágyazott C, részlegvezetés",
            "wk_mediso" => "Orvosi képfeldolgozás",
            "wk_bosch" => "Autóipari ECU fejlesztés és teszt — Body Computer, ablakemelő",
            "wk_porsche" => "Kereskedésmenedzsment rendszerek — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — ipari teszteszköz C#-ban",
            "wk_bitnok" => "Blockchain projektmenedzsment — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute adminisztráció",
            "wk_freelancer" => "Szabadúszó referenciamunkák",
            "wk_vortexledger" => "Elosztott Központi Bank — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Kamion Body Computer, teszt eszközök",
            "jr_test_dev" => "Bosch — Ablakemelő, Kamion Body Computer",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "Szabadúszó — superprof.hu, superprof.com",
            "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            "pj_labor" => "MOL AG — laborrendszer",
            "pj_erp_system" => "Bäko-Hungaria — vállalatirányítási rendszer",
            "pj_db_finance" => "Teamcom — Deutsche Bank építésfinanszírozás",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — multimédia szerkesztő",
            "pj_citibank" => "Teamcom — pénzmosás elleni védekezés",
            "pj_junction" => "Vilati — forgalmi csomópontvezérlés",
            "pj_btc5000" => "Vilati — forgalomirányító vezérlő",
            "pj_sk24" => "Vilati — lámpakapcsoló kártya, valós idejű szinkron",
            "pj_ocit" => "Vilati — részlegvezetés, OCIT szabvány",
            "pj_debrecen" => "Vilati — részlegvezetés, Debrecen projekt",
            "pj_medical" => "Mediso — orvosi képfeldolgozás",
            "pj_car_body" => "Bosch — személyautó Body Computer, C embedded",
            "pj_dcdc" => "Bosch — DC/DC átalakító, C embedded",
            "pj_erp_bosch" => "Bosch — erőforrásgazdálkodás, C#",
            "pj_test_designer" => "Bosch — teszttervező eszköz, C#",
            "pj_test_net" => "Bosch — tesztfejlesztő-framework, C#",
            "pj_truck_body" => "Bosch — kamion Body Computer, tesztmenedzsment",
            "pj_test_tools" => "Bosch — teszt eszközök feljavítása",
            "pj_window_lifter" => "Bosch — ablakemelő, automatizált tesztelés",
            "pj_contract" => "Porsche — szerződéskezelés, C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net, C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx, C++ linux/server",
            "pj_sms_email" => "Porsche — SMS-eMail, C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — ügyfélkártyák, C++ Linux/Windows",
            "pj_e_billing" => "Porsche — elektronikus számlázás, C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Auto App, C++ linux/server",
            "pj_mobil_car" => "Porsche — mobil-autóátvétel, C++ linux/server",
            "pj_supplier_inv" => "Porsche — szállító számlák, C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — ipari teszteszköz, C#",
            "pj_vortexledger" => "Bitnök — blockchain open ledger",
            "pj_georoute" => "Telekom — GIS/GeoRoute adminisztráció",
            "pj_ref1" => "Szabadúszó — magyar magántanár — https://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "Szabadúszó — magántanárként Amerikában — https://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
            "pj_phase1_genesis" => "Bitnök — Bitcoin felfedezés, Greencoin PoW kritika, bányászat https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT, NEM, Horizon (észt blockchain közjegyzői kísérlet)",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation alapító tag, M2M fizetés, DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly rövid blockchain, Byteball EMERALD és CHARM RWA tokenek",
            "pj_phase5_space" => "Vortexledger — Vortexledger koncepció, 3+D, NASA Titan, Vénusz élet, Kuiper-öv",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban, ZSOZSO utility token, CYBERFORINT elosztott pénznem https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL, Bäko-Hungaria, Telekom",
            "ex_c_win" => "Teamcom, Mediso — Windows asztali alkalmazások",
            "ex_c_embedded" => "Vilati, Bosch — mikrokontroller firmware",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linux szerver",
            "ex_csharp" => "Bosch, Sigmatek — .NET alkalmazások",
            "ex_sql" => "Porsche — adatbázisok, tárolt eljárások",
            "ex_multimedia" => "Teamcom — interaktív pénzügyi prezentációk",
            "ex_system_design" => "Vilati — forgalomirányítási rendszertervezés",
            "ex_project_mgmt" => "Vilati, Bitnök — projektmenedzsment",
            "ex_leading" => "Vilati — szoftverfejlesztő részleg vezetése",
            "ex_manual_test" => "Bosch, Porsche — funkcionális és regressziós tesztelés",
            "ex_auto_testing" => "Bosch — automatizált HW/SW tesztelés",
            "ex_auto_test_dev" => "Bosch — automatizált teszteszközök fejlesztése",
            "ex_test_mgmt" => "Bosch — tesztstratégia, tervezés, jelentéskészítés",
            // Main Characteristics hints
            "mc_strengths" => "Szakértelem, vezetés és problémamegoldás",
            "mc_weaknesses" => "Stresszkezelés és személyes korlátok",
            "mc_achievements" => "Test.NET, SK24 szinkronizáció, Vortexledger",
            "mc_countries" => "Magyarország, Németország, Ausztria, Florida (US)",
            "mc_languages" => "Magyar, német, angol",
            "mc_certificates" => "Diploma, PM, SQL, JavaScript, AI, vezetéstechnika",
            "mc_digital_skills" => "Széleskörű digitális ismeretek",
            "mc_hobbies" => "Fotózás, festészet, kerámia, utazás és több",
            // Tool hints
            "tl_visual_studio" => "Bosch, Vilati, Teamcom, Mediso",
            "tl_ms_office" => "Bosch — dokumentáció, tervezés",
            "tl_clearcase" => "Bosch — verziókezelés",
            "tl_clearquest" => "Bosch — hibakövetés",
            "tl_doors" => "Bosch — követelménymenedzsment",
            "tl_isystem" => "Bosch — mikrokontroller debuggolás",
            "tl_dspace" => "Bosch — HiL tesztelés",
            "tl_ni_teststand" => "Bosch — automatizált tesztelés",
            "tl_ni_cvi" => "Bosch — félautomatikus tesztelés",
            "tl_agilent" => "Bosch — mérőműszerek ablakemelő teszthez",
            "tl_opentest" => "Bosch — automatizált teszteszköz (most Vector)",
            "tl_authors_dream" => "Teamcom — multimédia szerkesztő",
            "tl_authorware" => "Teamcom — Citibank multimédia",
            "tl_python" => "Bosch — TestDesigner szkriptek",
            "tl_snow" => "Telekom — ITSM jegykezelés",
            "tl_keil" => "Vilati — C167 mikrokontroller fordító",
            "tl_cosmic" => "Bosch — autóipari mikrokontroller fordító",
            "tl_gnu_cc" => "Vilati — OCIT firmware Linux alatt",
            "tl_tornado" => "Vilati — VxWorks valós idejű fejlesztés",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — ipari vezérlőprogramozás",
            "tl_node_js" => "Bitnök — open ledger eszközök",
            "tl_digital_skills" => "Bitnök, Vortexledger — széleskörű digitális ismeretek blockchain és gazdaság területén",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "PDF generálás" }
    fn btn_export(&self) -> &'static str { "Szövegek mentése" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} Innentől lefelé a bejelölt feltételek szűrik a középső lap (Megjelenítés) tartalmát! Ha céget változtatsz, az alábbi jelölőnégyzetek automatikusan törlődnek." }

    fn weaknesses_modal_text(&self) -> &'static str { "Ha kíváncsi lettél többre is velem kapcsolatban, várok egy meghívót, hogy elbeszélgethessünk. Sokan visszaélhetnek gyengéimmel, ezért azt inkább nem osztom publikusan. Jól tudom ezeket a gyengeségeket fedezni, kezelni. Tanult PM, moderátor vagyok." }

    fn role_section_label(&self) -> &'static str { "Pozíció" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Szenior Nyílt Főkönyv Építész",
            "szm" => "Szoftvermérnök",
            "tm" => "Tesztmenedzser",
            "ca" => "Családapa",
            "mt" => "Magántanár",
            "ic" => "Ötletgazda / Múzsa",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Szenior Nyílt Főkönyv Építész",
            "szm" => "Szoftvermérnök",
            "tm" => "Tesztmenedzser",
            "ca" => "Családapa",
            "mt" => "Magántanár",
            "ic" => "Ötletgazda / Múzsa",
            _ => "Szoftvermérnök",
        }
    }
    fn role_target_title(&self) -> &'static str { "Célkitűzés" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "Tapasztalt szoftvermérnökként célommá vált 2008 óta, hogy kutassam \
                az akkoriban kialakult gazdasági válság okát és megoldást próbáljak építeni \
                a bankválságot kiváltó folyamatok ellensúlyozására. Tanulmányoztam közgazdasági \
                könyveket, közgazdászokkal, befektetőkkel találkoztam. Magam is próbálkoztam \
                a szokásos tőzsdéken több kevesebb sikerrel. 2010-ben kiköltöztünk a családdal \
                Ausztriába. A PORSCHE tisztelt meg egy full-stack fejlesztői feladattal. \
                Emellett rátaláltam az új gazdasági modell alapjának számító nyitott főkönyv, \
                open ledger technológiára - megismertem a Bitcoin-t. Követtem ezen iparág \
                kibontakozását, részt vettem projektekben is. Megsejtettem, hogy ez az irányzat \
                alapja lehet a közgazdaságtan pár ismert problémájának a megoldására, legalábbis \
                annak feljavítására. Azóta ebben az iparágban is tevékenykedek, és próbálok \
                magam is már új típusú gazdaságokat, fizetőeszközöket kidolgozni.",
            "szm" => "Tapasztalt szoftvermérnökként, több mint egy évtizedes iparági \
                tapasztalattal (különösen C, C#, C++, SQL, beágyazott rendszerek területén), \
                szeretném tudásomat és innovatív problémamegoldó készségemet \
                kamatoztatni. Célom, hogy magas minőségű szoftvermegoldások fejlesztésével \
                hozzájáruljak alkalmazóm gazdasági sikeréhez, \
                miközben folyamatosan fejlesztem szakmai ismereteimet az új technológiák terén.",
            "tm" => "Több évtizedes szoftverfejlesztési háttérrel rendelkezem, kiterjedt \
                tesztmenedzseri tapasztalattal komplex rendszerek területén. Szakértelmem \
                kiterjed a tesztelési folyamatok megtervezésére, menedzselésére és \
                automatizálására, valamint a minőségbiztosításra. Jártas vagyok a manuális \
                és automatizált tesztelés módszertanaiban.",
            "ca" => "Megmenteni a bolygónk a jövő generációi számára, hogy nekik is \
                legyen lehetőségük sikeres életet élni, csodálni és felfedezni a \
                természetet és az univerzumokat - valóságunk. Ehhez minden eszközt felhasználok, \
                legyen az technikai innováció, politikai aktivizmus vagy közösségi \
                összefogás. Fontos, hogy a gyermekeimmel az értékeinket közvetítsem.",
            "mt" => "Tanár családból származom. Finta István Nagyapám Marosvásárhelyen az Iskolák \
            felügyeletével volt megbízva, Kisbárkányban és Balatonakarattyán tanító volt, Kisbárkányban \
            máig őrzik emlékét. Finta István László Édesapám Ötvösmester volt és tanító is. Édesanyámat Ő tanította \
            meg az Aranyművességre, de engem is - időnként - odacsüccsentett a térére, és figyelhettem a \
            munkáját, sőt akár forraszthattam is, avagy présgépet kezelhettem már egészen kisgyermekként. 
            A fazekasság, akril festészet is szüleim által örökölt és gyermekeimnek továbbadott \
            kézügyességem miatt válhatott hobbimmá. Mikor megtanultam olvasni, elolvastam Ági nagynéném algoritmusokról szóló \
            egyetemi jegyzetét, élveztem az algoritmusokban rejlő lehetőségeket, és ez alapozta meg a későbbi \
            mesterségemet. Megtanultam, milyen fontos a tudás továbbadása, és azt is, hogyan lehet az \
            motiváltan megtanulni. Florida előtt elhatároztam, hogy a cryptocurrency irányzatban \
            szerzett tapasztalataimat és tudásomat a tanításban is kamatoztatom, hogy másokat is \
            bevezessek ennek a világnak a csodálatos és félelmetes rejtelmeibe",
            "ic" => "Egyesek túlérzékenynek, mások túl okosnak tartanak, mert valóban szenzibilis vagyok \
            nem csak a magam, de mások problémáira, elképzeléseire. Ha egy dolog így megfog, akkor elindul \
            bennem egy szál, amely keresi a dolog valódi okát, és a világot már ezen a szálon is szemlélni \
            kezdem önkéntelenül. Később egy egy ilyen analízis eredményt szokott hozni, néha évtizedekkel \
            később. Az egyetemen tanultam módszereket, amelyek támogatnak abban, hogy eme készségeimet megsokszorozzam \
            technikákkal, mint a moderáció, a brainstroming, az FMEA, ... és vannak saját technikáim is, néha észre \
            sem veszem, és megtalálok egy megoldást, lejegyzem, később megbeszélem érintettekkel, másokkal, \
            és tanulok a feedback-ekből, amelyek nagyon komolyan veszek, de néha eliminálom őket egy okos \
            kompromisszum érdekében. Nem csak a munkám során, de a hobbijaimmban is ez nagy lehetőség, örömmel \
            játszok az újjal, osztom meg másokkal, akár mint Open Source fejlesztés, találmány, és boldog vagyok, \
            ha azt mások is élvezni tudják. Örülök azért, ha rólam sem feledkeznek meg, de néha tudom, nincs más út, \
            elfogadom, ha elfelejtik a nevem, mert ez már a kerék feltalálójával is megesett, de pont ezért gondol \
            ma már mindenki arra az emberre, és nem a szabadalom esetleges későbbi bitorlójára. Az csak ideig-óráig \
            lehetett meghatározó, de esetemben sokszor azért, mert a szál, ami szalad bennem új és jobb eredményeket \
            produkál. Céljaim ilyen szálak az életemben, és ezek miatt mindig tudok hasznos elfoglaltságot találni. \
            Volt, amikor egy példát posztoltam az életben egy véletlen hibámról, avagy egy problémáról, és abból egy gyönyörű dal született. \
            Megtiszteltetésnek éreztem, hogy a Hölgy később Múzsájának nevezett nevesítés nélkül, de volt, \
            amikor más egy személyes találkozón utalt arra, hogy az ötlet Tőlem származott.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Erősségek" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Termék- és folyamatmenedzsment",
                 "Különböző banki és autóipari rendszerek fejlesztésében, támogatásában és optimalizálásában szerzett gyakorlat."),
                ("Analitikus szemlélet",
                 "Komplex szoftveres és HW közeli programozási feladatok megoldása."),
                ("Precíz munkavégzés",
                 "Részletekre való odafigyelés és pontos dokumentáció."),
                ("Együttműködés és kommunikáció",
                 "Fejlesztői csapatok vezetésében és társterületekkel való együttműködésben szerzett tapasztalat."),
                ("Agilis környezet",
                 "Digitális csatornák és agilis fejlesztési környezet ismerete."),
            ],
            "szm" => &[
                ("Szoftverfejlesztés és tesztelés",
                 "Széleskörű tapasztalat C, C++, C# nyelvekkel, beleértve valós idejű rendszerek szinkronizációját és automatizált tesztkeretrendszerek kidolgozását."),
                ("Rendszerszintű gondolkodás",
                 "Gépészmérnöki háttér, amely segíti a hardver-közeli programozást és komplex mechatronikai rendszerek megértését."),
                ("Projektmenedzsment és vezetés",
                 "Szoftverfejlesztő részleg vezetése, rendszerteszt-koordináció, Scrum és ISTQB módszertanok ismerete."),
                ("Technológiai sokszínűség",
                 "Linux, Windows, SQL, webfejlesztés és DLT koncepciók ismerete."),
                ("Problémamegoldás",
                 "Gyors tanulási készség, kiváló hibakeresési és javítási képesség."),
            ],
            "tm" => &[
                ("Minőségorientált megközelítés",
                 "Elkötelezettség a legmagasabb szakmai előírásoknak való megfelelés iránt (ISTQB, Bosch belső standardok)."),
                ("Proaktív problémamegoldás",
                 "Módszeres és kitartó problémagyökér-keresés, optimális megoldások vagy kompromisszumok megtalálása."),
                ("Prototípusok és frameworkök",
                 "Belső teszt-frameworkök (pl. Test.NET) tervezése és kivitelezése a tesztautomatizálás megvalósításához."),
                ("Realisztikus tesztelési stratégia",
                 "A tesztelési környezet validációjának és a teszteredmények produkálásának összehangolása a tervezés során."),
            ],
            "ca" => &[
                ("Kitartás",
                 "A célok elérése érdekében kitartó és céltudatos hozzáállás."),
                ("Megértés mások irányában",
                 "Empátia és nyitottság a család és a közösség tagjai felé."),
                ("Mély emberség",
                 "Az emberi értékek tisztelete és a harmonikus együttélés keresése."),
                ("Kompromisszumkészség és kreativitás",
                 "Rugalmas gondolkodás és kreatív megoldások keresése a mindennapi kihívásokra."),
                ("Vizualitás, térlátás, esztétikai érzék",
                 "A szépség és a formavilág iránti érzékenység, amely a hobbi tevékenységekben is megnyilvánul."),
            ],
            "mt" => &[
                ("Éltechnológiák (cutting edge technologies) követésében szerzett jártasság",
                 "Gimnáziumi tanárom (a fizikus Marx György fia, Marx László Tanár Úr, Laci) \
                 fordította, tette tudatossá, figyelmem az éltechnológiákra. Azóta követtem a számítástechnika \
                 alakulását tudatosan. Már 1983-ban oktattam IT-t a Kaffka Margit gimnáziumban. Basic/Z80 gépi kód \
                 a HT1080Z-re (TRS80 magyar megfelelője). 2011 óta követem a kialakuló Fintech iparágat. Akkor elhatároztam, \
                 hogy nevesített mérnökként követem, irányítom ezt a témát, ifinta és ifinta66 néven publikáltam főleg."),
                ("Türelem és empátia",
                 "Egyéni tanulási tempó figyelembevétele és személyre szabott oktatás."),
                ("Gyakorlatias megközelítés",
                 "Valós projekttapasztalatokra épülő, alkalmazható tudás átadása."),
                ("Kommunikációs készség",
                 "Bonyolult fogalmak egyszerű és érthető módon történő magyarázata."),
            ],
            "ic" => &[
                ("Érzékenység, kreativitás és kitartás",
                 "Szenzibilis vagyok a problémákra és elképzelésekre, kreatív megoldásokat keresek, és kitartóan dolgozom a céljaim eléréséért."),
                ("Türelem és empátia",
                 "Megtalálom a módját, hogy mások problémáit és elképzeléseit megértsem, és együttműködve, de akár magamban is, a megoldás elkészül."),
                ("Mérnöki végzettség, eszközrendszer, gyakorlatias megközelítés",
                 "Gépészmérnöki végzettség mély elektronikai és informatikai jártassággal és széleskörű eszközismeretem lehetővé teszi, hogy komplex problémákra gyakorlati megoldásokat találjak."),
                ("Kommunikációs készség",
                 "Bonyolult fogalmak egyszerű és érthető módon történő megközelítése. A dokumentáció szerepének tisztelete, és a különböző kultúrák dokumentálási igényeinek, hibáinak ismerete, azok ötvözése a jobb megoldás érdekében."),
                ("Radikalista technikák ismerete és gyakorlati alkalmazásában jártasság",
                 "Néha a problémát legkönnyebben csak a tábla letörlése után lehet érthetően felvázolni. Amíg valaki a részletekkel bajlódik, én gondolok a Gordiuszi csomóra is."),
                ("Sokszínű kultúrális háttér, sok nézőpont haszálata, csapatmunka",
                 "Keleti kultúrák, Művészetek, Európa, USA — különböző, néha teljesen eltérő környezetekben szerzett tapasztalatok, ismeretek, amely az újdonság megtalálására nélkülözhetetlen. A másság tisztelete, amelynek alapja a korábbiak alapos analízise. Az új mindig más. A kérdés csak az, hogy a más az több-e, és miért?"),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Gyengéim" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Kis kíváncsi :D ...", ""),
                // ("Túlzottan megbízok a kollégákban, ...",
                //  "... néha túl későn veszem észre, hogy valaki nem teljesíti a vállalt feladatot, és akkor már nehéz korrigálni. \
                //  Meg elrontja ez a csapatszellemet. Ezért igyekszem a projektmenedzsment eszközeivel, mint az alapos tervezés, \
                //  peer review alkalmazása mindenhol és a minőség, pontosság szimpátiát mellőző megkövetelésével. \
                //  Ebben segít liberális, a másságot elfogadó, előítéleteket mellőzni képes, a gyengeségeket elfogadó, azokat \
                //  megfelelő kompenzáció kialakítására képes, segítő természetem."),
                // ("Túlzottan támogatom a kollégáimat.",
                //  "Ezt ki szokták használni egyesek, és az kizökkent a nyugalomból. Nem jó. Tudom ilyenkor a felsőbb management \
                //  támogatását, tanácsát kérni és elfogadni. Igyekszem a mickromanagement eszközrendszerét kerülni."),
            ],
            _ => &[
                ("Kis kíváncsi :D ...", ""),
                // ("A stresszben az alaptermészetem a blokkolás",
                //  "A három stressz típusból én az vagyok, aki blokkolódik és nem tud még gondolkozni se rendesen, \
                //  ha presszionálják. Próbáltam ezen változtatni, és vannak technikáim a stressz elkerülésére, \
                //  mint az alapos, előretekintő tervezés, todo lista, lazító gyakorlatok, szünetek, ritmusos élet, \
                //  étkezés és pihenés, de ezt nálam pontosan tartani érdemes, nem haladhatja meg a 2-3 napot \
                //  az az időszak, amikor ez az alap borulhat. Ha borul, úgy egy hónap helyreraknom az egészségem. \
                //  Van, aki ezzel életemben visszaélt, ezért titkoltam, de az utóbbi években már változni \
                //  kezdtem ilyen tekintetben. Nem lettem a szorgos típus, időnként megengedem magamnak, \
                //  hogy presszionálásra verbálisan agresszívan reagáljak és az segít pár perc alatt. \
                //  Lenyugszom, és tudok halkulni, meg gondolkozni újra."),
                // ("Zavarba jövök, néha dühös leszek, ha valaki kinevet, ...",
                //  "... főleg, ha tehetelen vagyok a kialakult, esetleg megalázó helyzetben. A butaság rosszindulattal párosulva nagyon tud dühíteni. \
                //  Ugynanezt érzem, ha erősebb teszi mindezt nála gyengébbel, de akkor nem nyelem le a reakcióm, beavatkozom néha meggondolatlanul, akár \
                //  erőfölény ellenében is. Nem mindig jó, de később bírok a tükörbe nézni."),
                // ("Dühös leszek, ha valaki kinevet, ...",
                //  "... főleg, ha tehetelen vagyok a kialakult, esetleg megalázó helyzetben. A butaság rosszindulattal párosulva nagyon tud dühíteni. \
                //  Ugynanezt érzem, ha erősebb teszi mindezt nála gyengébbel, de akkor nem nyelem le a reakcióm, beavatkozom néha meggondolatlanul, akár \
                //  erőfölény ellenében is. Nem mindig jó, de később bírok a tükörbe nézni."),
                // ("Nem tudom hogy minőségben hol a határ.",
                //  "Túltolom a dolgot. Igyekszem tervezni, több verziót készíteni és lépésekben fejleszteni - szünetekkel, és \
                //  a feedback-et nagyon komolyan veszem, néha túlságosan is :D Néha évekre felhagyok valamivel, mert a feedback alapján \
                //  elkeseredem. Van sok szál az életemben, tudok tehát ésszel is szüneteket beiktatni, és az igazán segítő feedback-et kivárni."),
                // ("Azt hiszem mindenkiről, hogy tudja azt, amit én.",
                //  "Túl gyorsan próbálok megvilágítani dolgokat. Felpörgök, és a másik fél elveszti a fonalat, ha nem jelez időben. \
                //  Mivel tanult moderátor vagyok, igyekszem ezt elkerülni, de néha előfordulhat, hogy túl gyorsan haladok, de a tanult technikák támogatnak \
                //  ennek elkerülésében. Vissza is szoktam kérdezni, és elérem a feedback-et, ami kell a továbbhaladáshoz. \
                //  Türelemmel tudok lassulni, olyan megközelítést választani, amit a másik fél is ért. De le is állok, ha szükséges."),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "Hobbik" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(gyermekkorom óta foglalkoztat az ábrázolás, festészet, szobrászat lehetősége és erre gyermekeimet is tanítom)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Fotózás", "gettyimages"),
            ("Akrilfestészet", "Miami"),
            ("Kerámiák készítése", "Budapest / London"),
            ("Utazás, kirándulás", ""),
            ("Csillagászat", ""),
            ("Kertészet", ""),
            ("Gasztronómia", ""),
            ("Házautomatizálás", ""),
            ("Fütyürészés", "Az utóbbi pár évben megtanultam fütyürészni. Néha teszem. Elnézést érte."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Ez egy PWA App, a böngésződből menteni tudod mobilon App-ként a főképernyőre mintha natív App lenne"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "A PDF ezzel a webalkalmazással készült. (c) 2006 Finta István és GitHub copilot cowork."
    }
}
