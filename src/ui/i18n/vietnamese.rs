use super::UiI18n;

pub struct VietnameseUi;

impl UiI18n for VietnameseUi {
    fn tab_profile(&self) -> &'static str { "Hồ sơ" }
    fn tab_filter(&self) -> &'static str { "Bộ lọc" }
    fn tab_display(&self) -> &'static str { "Hiển thị" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "Thạc sĩ Kỹ thuật Cơ khí, Robot & Tin học" }
    fn profile_title(&self) -> &'static str { "Kỹ sư phần mềm" }
    fn profile_location(&self) -> &'static str { "Austria" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "Kỹ năng kỹ thuật" }
    fn section_countries(&self) -> &'static str { "Quốc gia" }
    fn section_languages(&self) -> &'static str { "Kỹ năng ngôn ngữ" }
    fn section_companies(&self) -> &'static str { "Công ty" }
    fn section_certificates(&self) -> &'static str { "Chứng chỉ" }
    fn filter_select_all(&self) -> &'static str { "Chọn tất cả" }
    fn filter_clear_all(&self) -> &'static str { "Xóa tất cả" }

    fn section_job_roles(&self) -> &'static str { "Vai trò công việc" }
    fn section_projects(&self) -> &'static str { "Dự án" }
    fn section_tools(&self) -> &'static str { "Công cụ" }
    fn section_project_experience(&self) -> &'static str { "Kinh nghiệm dự án" }

    fn section_main_chars(&self) -> &'static str { "Đặc điểm nổi bật của tôi" }
    fn role_achievements_title(&self) -> &'static str { "Thành tựu nổi bật" }
    fn digital_skills_title(&self) -> &'static str { "Kỹ năng số" }
    fn digital_skills_text(&self) -> &'static str {
        "Toàn diện.\n\n\
         Hệ điều hành: Windows, Debian Linux, iOS, Android, OSX, VxWorks, ...\n\
         Công cụ phát triển, makefile, trình biên dịch (C, C#, C++, một ít Rust, ...), \
         trình thông dịch (Python, ...), trình soạn thảo văn bản (nano, kate, MS Code, ...)\n\
         MS Office, Word, Excel, ... (kể cả Libre Office và tương tự), trình duyệt, \
         ứng dụng web, dịch vụ đám mây (Vultr, Oracle, ...)\n\
         Ứng dụng đồ họa, OpenSCAD (thiết kế 3D), Eagle (thiết kế mạch), Gimp, \
         công cụ chụp màn hình, công cụ chỉnh sửa ảnh, ...\n\
         Kiến thức AI cơ bản, kiến thức DLT (Distributed Ledger Technology) nâng cao, \
         Stellar Network, smart contract, ... phát triển web cơ bản: HTML5, CSS, \
         JavaScript, một ít React, một ít NodeJS, ...\n\n\
         Tôi tiếp thu nhanh ứng dụng, ngôn ngữ lập trình và hệ điều hành."
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Khung phát triển kiểm thử Test.NET",
             "Sau này được Bosch bán cho Vector."),
            ("Đồng bộ thẻ chuyển mạch đèn SK24",
             "Đồng bộ thời gian thực các tiến trình nội bộ của thẻ chuyển mạch đèn điều khiển giao thông với sóng sin của lưới điện."),
            ("Khái niệm Vortexledger",
             "Khái niệm sổ cái mở và kinh tế dựa trên trao đổi hàng đổi hàng."),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "Chọn mục ở tab Bộ lọc để xem chi tiết tại đây." }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C (nhúng)",
            "c_win_gui" => "C (Windows/GUI)",
            "cpp_win_gui" => "C++ (Windows/GUI)",
            "cpp_linux_server" => "C++ (Linux/Server)",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "Tiền mã hóa / Sổ cái mở",
            "multimedia" => "Lập trình đa phương tiện",
            "system_design" => "Thiết kế hệ thống",
            "project_management" => "Quản lý dự án",
            "test_management" => "Quản lý kiểm thử",
            "automated_testing" => "Kiểm thử tự động",
            "manual_testing" => "Kiểm thử thủ công",
            "erp" => "Hệ thống ERP",
            "administration" => "Quản trị hệ thống",
            "leading" => "Lãnh đạo",
            "auto_test_dev" => "Phát triển kiểm thử tự động",
            // Quốc gia
            "hungary" => "Hungary",
            "germany" => "Đức",
            "austria" => "Áo",
            "usa" => "Florida, Mỹ",
            // Languages
            "lang_hungarian" => "Tiếng Hungary",
            "lang_german" => "Tiếng Đức",
            "lang_english" => "Tiếng Anh",
            // Công ty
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
            // Chứng chỉ
            "cert_diploma" => "Bằng đại học",
            "cert_pm" => "Chứng chỉ PM (PMCC)",
            "cert_sql" => "Cơ sở dữ liệu & SQL cơ bản",
            "cert_js" => "Chứng chỉ JavaScript",
            "cert_ai" => "Lập trình với AI",
            "cert_driving" => "Kỹ thuật lái xe nâng cao",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "Hội thảo ISTQB",
            "cert_presentation" => "Kỹ thuật thuyết trình",
            "cert_access" => "MS Access 2003 (Trung cấp)",
            "cert_canoe" => "CANoe cơ bản",
            "cert_dotnet" => "Khóa học .NET, C#",
            "cert_moderation" => "Điều phối – Cơ bản",
            "cert_daf" => "Tiếng Đức ngoại ngữ",
            "cert_germanistik" => "Học kỳ hè quốc tế ngữ văn Đức",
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
            "jr_admin" => "Quản trị viên",
            "jr_sw_dev" => "Lập trình viên phần mềm, Kiến trúc sư",
            "jr_dept_head" => "Trưởng bộ phận, Kiến trúc sư Hệ thống",
            "jr_tester" => "Kiểm thử viên",
            "jr_test_mgr" => "Quản lý kiểm thử",
            "jr_test_dev" => "Lập trình viên kiểm thử",
            "jr_project_mgr" => "Quản lý dự án",
            "jr_tutor" => "Gia sư",
            "jr_idea_creator" => "Người tạo ý tưởng",
            "jr_investor" => "Nhà đầu tư",
            "jr_trader" => "Nhà giao dịch",
            "jr_moderator" => "Điều phối viên",
            // Projects (Sankey)
            "pj_labor" => "Phòng thí nghiệm",
            "pj_erp_system" => "Hệ thống ERP",
            "pj_db_finance" => "Deutsche Bank Building Financing",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibank chống rửa tiền",
            "pj_junction" => "Công cụ điều khiển giao lộ",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "Debrecen",
            "pj_medical" => "Ảnh y khoa",
            "pj_car_body" => "Máy tính thân xe",
            "pj_dcdc" => "Bộ chuyển đổi DC/DC",
            "pj_erp_bosch" => "ERP / Lập kế hoạch tài nguyên",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "Máy tính thân xe tải",
            "pj_test_tools" => "Cải tiến công cụ kiểm thử",
            "pj_window_lifter" => "Nâng kính cửa",
            "pj_contract" => "Hợp đồng (Auftrag)",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "Thẻ khách hàng",
            "pj_e_billing" => "Hóa đơn điện tử",
            "pj_mein_auto" => "Mein-Auto App",
            "pj_mobil_car" => "Bàn giao xe di động",
            "pj_supplier_inv" => "Kiểm soát hóa đơn nhà cung cấp",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Gia sư sổ cái mở (tiếng Hungary)",
            "pj_ref2" => "Gia sư tiền mã hóa (tiếng Anh)",
            "pj_phase1_genesis" => "Bitcoin Genesis",
            "pj_phase2_altcoins" => "NXT, NEM & Horizon",
            "pj_phase3_iota" => "Giai đoạn sáng lập IOTA",
            "pj_phase4_rwa" => "Curtly, Byteball & RWA",
            "pj_phase5_space" => "Vortexledger Genesis",
            "pj_phase6_stellar" => "Stellar Soroban & ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "Quản trị",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C nhúng",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/server",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "Lập trình đa phương tiện",
            "ex_system_design" => "Thiết kế hệ thống",
            "ex_project_mgmt" => "Quản lý dự án",
            "ex_leading" => "Lãnh đạo",
            "ex_manual_test" => "Kiểm thử thủ công",
            "ex_auto_testing" => "Kiểm thử tự động",
            "ex_auto_test_dev" => "Phát triển kiểm thử tự động",
            "ex_test_mgmt" => "Quản lý kiểm thử",
            // Main Characteristics
            "mc_strengths" => "Điểm mạnh",
            "mc_weaknesses" => "Điểm yếu",
            "mc_achievements" => "Thành tựu nổi bật",
            "mc_countries" => "Quốc gia",
            "mc_languages" => "Kỹ năng ngôn ngữ",
            "mc_certificates" => "Chứng chỉ",
            "mc_digital_skills" => "Kỹ năng số",
            "mc_hobbies" => "Sở thích",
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
            "tl_digital_skills" => "Kỹ năng số toàn diện",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "Firmware vi điều khiển cho hệ thống giao thông & ECU ô tô",
            "c_win_gui" => "Ứng dụng desktop Windows bằng C",
            "cpp_win_gui" => "Ứng dụng Windows GUI bằng C++",
            "cpp_linux_server" => "Phát triển phía máy chủ Linux bằng C++",
            "csharp" => "C# (.NET) — công cụ kiểm thử, ERP, Prüfloader",
            "sql" => "Truy vấn cơ sở dữ liệu, stored procedure",
            "rust" => "Rust + Dioxus + WebAssembly cho ứng dụng web",
            "cryptocurrencies" => "DLT, tiền mã hóa, Stellar Network, khái niệm sổ cái mở",
            "multimedia" => "Đa phương tiện & thuyết trình tương tác",
            "system_design" => "Kiến trúc & thiết kế hệ thống điều khiển giao thông",
            "project_management" => "Dẫn dắt nhóm và quản lý dự án",
            "test_management" => "Chiến lược kiểm thử, lập kế hoạch và báo cáo",
            "automated_testing" => "Phát triển kiểm thử HW/SW tự động",
            "manual_testing" => "Kiểm thử chức năng & kiểm thử hồi quy",
            "erp" => "Hệ thống lập kế hoạch tài nguyên doanh nghiệp",
            "administration" => "Quản trị hệ thống & mạng",
            "leading" => "Vilati — lãnh đạo bộ phận phát triển phần mềm",
            "auto_test_dev" => "Bosch — phát triển công cụ kiểm thử tự động",
            "hungary" => "Vilati, Mediso, MOL, Bäko-Hungaria, Bitnök, Telekom",
            "germany" => "Teamcom, Bosch",
            "austria" => "Porsche Informatik, Sigmatek",
            "usa" => "Freelancer",
            "lang_hungarian" => "Tiếng mẹ đẻ",
            "lang_german" => "Từng giao tiếp được, lâu không dùng",
            "lang_english" => "Giao tiếp cơ bản, tài liệu kỹ thuật, e-mail, chat",
            "mol" => "Quản trị hệ thống phòng thí nghiệm",
            "bako" => "Quản trị hệ thống ERP",
            "teamcom" => "Phần mềm đa phương tiện tài chính — Deutsche Bank, Citibank, C&L",
            "vilati" => "Điều khiển giao lộ giao thông, C nhúng, lãnh đạo bộ phận",
            "mediso" => "Xử lý ảnh y khoa",
            "bosch" => "Phát triển & kiểm thử ECU ô tô — Body Computer, nâng kính cửa",
            "porsche" => "Hệ thống quản lý đại lý — C++ Linux/Windows, SQL",
            "sigmatek" => "Prüfloader.NET — công cụ kiểm thử công nghiệp bằng C#",
            "bitnok" => "Quản lý dự án blockchain — VortexLedger",
            "telekom" => "Quản trị GIS / GeoRoute",
            "freelancer" => "Công trình tham khảo tự do — superprof.hu, superprof.com",
            "vortexledger" => "Ngân hàng trung ương phân tán — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "Bằng đại học ngành kỹ thuật",
            "cert_pm" => "Chứng chỉ quản lý dự án — PMCC",
            "cert_sql" => "Khóa học cơ sở dữ liệu và SQL cơ bản",
            "cert_js" => "Chứng chỉ phát triển JavaScript",
            "cert_ai" => "Khóa học lập trình với AI",
            "cert_driving" => "Kỹ thuật lái xe nâng cao vì an toàn",
            "cert_scrum" => "Scrum — khóa học nội bộ PORSCHE",
            "cert_istqb" => "Hội thảo ISTQB — khóa học nội bộ Bosch",
            "cert_presentation" => "Kỹ thuật thuyết trình — khóa học Develor",
            "cert_access" => "MS Access 2003 (trung cấp) — Controll Training",
            "cert_canoe" => "CANoe cơ bản — VECTOR",
            "cert_dotnet" => ".NET, C# khóa học — BME",
            "cert_moderation" => "Điều phối — cơ bản — nội bộ Bosch",
            "cert_daf" => "Tiếng Đức ngoại ngữ — ĐH Friedrich Schiller Jena (học bổng TEMPUS)",
            "cert_germanistik" => "Học kỳ hè quốc tế ngữ văn Đức — FSU Jena",
            // Workplace hints
            "wk_mol" => "Quản trị hệ thống phòng thí nghiệm",
            "wk_bako" => "Quản trị hệ thống ERP",
            "wk_teamcom" => "Phần mềm đa phương tiện tài chính — Deutsche Bank, Citibank, C&L",
            "wk_vilati" => "Điều khiển giao lộ giao thông, C nhúng, lãnh đạo bộ phận",
            "wk_mediso" => "Xử lý ảnh y khoa",
            "wk_bosch" => "Phát triển & kiểm thử ECU ô tô — Body Computer, nâng kính cửa",
            "wk_porsche" => "Hệ thống quản lý đại lý — C++ Linux/Windows, SQL",
            "wk_sigmatek" => "Prüfloader.NET — công cụ kiểm thử công nghiệp bằng C#",
            "wk_bitnok" => "Quản lý dự án blockchain — VortexLedger",
            "wk_telekom" => "Quản trị GIS / GeoRoute",
            "wk_freelancer" => "Công trình tham khảo tự do",
            "wk_vortexledger" => "Ngân hàng trung ương phân tán — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL, Bäko-Hungaria, Telekom",
            "jr_sw_dev" => "Teamcom, Vilati, Mediso, Bosch, Porsche, Sigmatek",
            "jr_dept_head" => "Vilati — OCIT, Debrecen",
            "jr_tester" => "Bosch, Porsche Informatik",
            "jr_test_mgr" => "Bosch — Máy tính thân xe tải, test tools",
            "jr_test_dev" => "Bosch — Nâng kính cửa, Máy tính thân xe tải",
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
            "pj_truck_body" => "Bosch — Máy tính thân xe tải, test management",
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
            "ex_c_win" => "Teamcom, Mediso — ứng dụng desktop Windows",
            "ex_c_embedded" => "Vilati, Bosch — firmware vi điều khiển",
            "ex_cpp_win" => "Mediso, Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ máy chủ Linux",
            "ex_csharp" => "Bosch, Sigmatek — ứng dụng .NET",
            "ex_sql" => "Porsche — cơ sở dữ liệu, stored procedure",
            "ex_multimedia" => "Teamcom — thuyết trình tài chính tương tác",
            "ex_system_design" => "Vilati — thiết kế hệ thống điều khiển giao thông",
            "ex_project_mgmt" => "Vilati, Bitnök — quản lý dự án",
            "ex_leading" => "Vilati — lãnh đạo bộ phận phát triển phần mềm",
            "ex_manual_test" => "Bosch, Porsche — kiểm thử chức năng và hồi quy",
            "ex_auto_testing" => "Bosch — kiểm thử HW/SW tự động",
            "ex_auto_test_dev" => "Bosch — phát triển công cụ kiểm thử tự động",
            "ex_test_mgmt" => "Bosch — chiến lược kiểm thử, lập kế hoạch và báo cáo",
            // Main Characteristics hints
            "mc_strengths" => "Chuyên môn, lãnh đạo và giải quyết vấn đề",
            "mc_weaknesses" => "Quản lý căng thẳng và giới hạn cá nhân",
            "mc_achievements" => "Test.NET, đồng bộ SK24, Vortexledger",
            "mc_countries" => "Hungary, Đức, Áo, Florida (Mỹ)",
            "mc_languages" => "Tiếng Hungary, Tiếng Đức, Tiếng Anh",
            "mc_certificates" => "Bằng đại học, PM, SQL, JavaScript, AI, lái xe",
            "mc_digital_skills" => "Kỹ năng số toàn diện",
            "mc_hobbies" => "Nhiếp ảnh, hội họa, gốm sứ, du lịch và nhiều hơn",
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
            "tl_snow" => "Telekom — hệ thống ticket ITSM",
            "tl_keil" => "Vilati — trình biên dịch vi điều khiển C167",
            "tl_cosmic" => "Bosch — trình biên dịch vi điều khiển ô tô",
            "tl_gnu_cc" => "Vilati — firmware OCIT trên Linux",
            "tl_tornado" => "Vilati — phát triển thời gian thực VxWorks",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — lập trình bộ điều khiển công nghiệp",
            "tl_node_js" => "Bitnök — công cụ sổ cái mở",
            "tl_digital_skills" => "Bitnök, Vortexledger — kỹ năng số rộng trong blockchain & kinh tế",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "Tạo PDF" }
    fn btn_export(&self) -> &'static str { "Xuất văn bản" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} Từ đây trở đi, các mục được chọn sẽ lọc nội dung của tab Hiển thị! Nếu bạn thay đổi lựa chọn công ty, các ô chọn bên dưới sẽ tự động được xóa." }

    fn weaknesses_modal_text(&self) -> &'static str { "Nếu bạn muốn tìm hiểu thêm về tôi, tôi rất mong nhận được lời mời để chúng ta có thể trò chuyện. Nhiều người có thể lợi dụng điểm yếu của tôi, vì vậy tôi không muốn chia sẻ chúng công khai. Tôi biết cách che chắn và quản lý những điểm yếu này. Tôi là PM và moderator đã được đào tạo bài bản." }

    fn role_section_label(&self) -> &'static str { "Vai trò" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "Kiến trúc sư Trưởng Sổ cái Mở",
            "szm" => "Kỹ sư phần mềm",
            "tm" => "Quản lý kiểm thử",
            "ca" => "Người cha gia đình",
            "mt" => "Gia sư",
            "ic" => "Người tạo ý tưởng / Nàng thơ",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "Kiến trúc sư Trưởng Sổ cái Mở",
            "szm" => "Kỹ sư phần mềm",
            "tm" => "Quản lý kiểm thử",
            "ca" => "Người cha gia đình",
            "mt" => "Gia sư",
            "ic" => "Người tạo ý tưởng / Nàng thơ",
            _ => "Kỹ sư phần mềm",
        }
    }
    fn role_target_title(&self) -> &'static str { "Mục tiêu" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "Là một kỹ sư phần mềm giàu kinh nghiệm, từ năm 2008 mục tiêu của tôi là nghiên cứu nguyên nhân của các cuộc khủng hoảng kinh tế và xây dựng giải pháp thực tế để giảm tác động của chúng. Tôi kết hợp kinh nghiệm kỹ thuật với tư duy sản phẩm và kinh tế để phát triển các mô hình thanh toán và kinh doanh bền vững hơn.",
            "szm" => "Với hơn một thập kỷ kinh nghiệm trong ngành (đặc biệt C, C#, C++, SQL, hệ thống nhúng), tôi muốn áp dụng kiến thức và tư duy giải quyết vấn đề sáng tạo để xây dựng giải pháp phần mềm chất lượng cao, mang lại giá trị kinh doanh rõ ràng.",
            "tm" => "Với nền tảng phát triển phần mềm nhiều thập kỷ, tôi có kinh nghiệm sâu về quản lý kiểm thử hệ thống phức tạp: lập kế hoạch, tổ chức, tự động hóa kiểm thử và đảm bảo chất lượng bằng cả kiểm thử thủ công lẫn tự động.",
            "ca" => "Mục tiêu của tôi là góp phần gìn giữ hành tinh cho thế hệ tương lai, để các con có cơ hội sống tốt đẹp, khám phá thiên nhiên và vũ trụ. Tôi theo đuổi điều này qua đổi mới công nghệ, hợp tác cộng đồng và các giá trị nhân văn.",
            "ic" => "Tôi nhạy cảm với vấn đề và ý tưởng, nên thường nhìn ra những mối liên hệ mà người khác bỏ qua. Tôi thích tạo ra giải pháp mới, thử nghiệm, ghi chép, trao đổi với cộng sự và liên tục cải tiến từ phản hồi. Đó là động lực chính trong cả công việc lẫn đam mê cá nhân của tôi.",
            "mt" => "Tôi xuất thân từ gia đình có truyền thống dạy học. Việc truyền đạt kiến thức luôn là một phần cốt lõi trong cuộc sống của tôi. Tôi tập trung vào cách dạy dễ hiểu, thực hành, giúp người học nắm bản chất vấn đề và tự tin ứng dụng kiến thức vào thực tế.",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "Điểm mạnh" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("Quản lý sản phẩm & quy trình", "Kinh nghiệm xây dựng, vận hành và tối ưu các hệ thống trong lĩnh vực ngân hàng và ô tô."),
                ("Tư duy phân tích", "Giải quyết các bài toán kỹ thuật phức tạp ở cả mức phần mềm và phần cứng."),
                ("Chính xác & chú ý chi tiết", "Làm việc tỉ mỉ, tài liệu rõ ràng và nhất quán."),
                ("Hợp tác & giao tiếp", "Kinh nghiệm dẫn dắt nhóm phát triển và phối hợp liên phòng ban."),
                ("Môi trường Agile", "Hiểu biết tốt về kênh số và quy trình phát triển linh hoạt."),
            ],
            "szm" => &[
                ("Phát triển phần mềm & kiểm thử", "Kinh nghiệm rộng với C, C++, C#, đồng bộ thời gian thực và khung kiểm thử tự động."),
                ("Tư duy hệ thống", "Nền tảng cơ khí hỗ trợ tốt cho lập trình mức thấp và hệ thống mechatronic phức tạp."),
                ("Quản lý dự án & lãnh đạo", "Điều phối nhóm phát triển, kiểm thử hệ thống, vận dụng Scrum và ISTQB."),
                ("Đa dạng công nghệ", "Thành thạo Linux, Windows, SQL, web và các khái niệm DLT."),
                ("Giải quyết vấn đề", "Học nhanh, phân tích lỗi tốt và khắc phục sự cố hiệu quả."),
            ],
            "tm" => &[
                ("Định hướng chất lượng", "Cam kết tiêu chuẩn nghề nghiệp cao (ISTQB, chuẩn nội bộ Bosch)."),
                ("Giải quyết vấn đề chủ động", "Phân tích nguyên nhân gốc có hệ thống, tìm giải pháp tối ưu hoặc thỏa hiệp hợp lý."),
                ("Nguyên mẫu & framework", "Thiết kế và triển khai framework kiểm thử nội bộ (ví dụ Test.NET)."),
                ("Chiến lược kiểm thử thực tế", "Đồng bộ xác thực môi trường kiểm thử với tiến độ tạo kết quả kiểm thử."),
            ],
            "ca" => &[
                ("Kiên trì", "Tiếp cận mục tiêu một cách bền bỉ và quyết tâm."),
                ("Thấu hiểu người khác", "Đồng cảm và cởi mở với gia đình và cộng đồng."),
                ("Nhân văn sâu sắc", "Tôn trọng giá trị con người và tìm kiếm sự hài hòa."),
                ("Sáng tạo & biết thỏa hiệp", "Linh hoạt tư duy để giải quyết các thách thức hằng ngày."),
                ("Cảm quan thẩm mỹ", "Nhạy cảm với hình khối và cái đẹp, thể hiện rõ trong sở thích cá nhân."),
            ],
            "mt" => &[
                ("Theo sát công nghệ mới", "Liên tục cập nhật các xu hướng công nghệ mũi nhọn và chuyển hóa thành nội dung học dễ hiểu."),
                ("Kiên nhẫn & đồng cảm", "Tôn trọng tốc độ học riêng của từng người học."),
                ("Định hướng thực hành", "Truyền đạt kiến thức có thể áp dụng ngay từ kinh nghiệm dự án thực tế."),
                ("Kỹ năng giao tiếp", "Giải thích khái niệm phức tạp theo cách đơn giản và dễ tiếp cận."),
            ],
            "ic" => &[
                ("Nhạy cảm, sáng tạo, bền bỉ", "Nhận diện vấn đề nhanh, tìm giải pháp mới và theo đuổi đến cùng."),
                ("Kiên nhẫn & thấu cảm", "Hiểu góc nhìn của người khác để cùng xây lời giải hiệu quả."),
                ("Nền tảng kỹ thuật chắc", "Kiến thức kỹ thuật rộng giúp biến ý tưởng thành giải pháp khả thi."),
                ("Giao tiếp rõ ràng", "Trình bày ý tưởng phức tạp một cách mạch lạc, dễ hiểu."),
                ("Kỹ thuật sáng tạo nâng cao", "Kết hợp tư duy hệ thống với brainstorming, moderation và phân tích rủi ro."),
                ("Góc nhìn đa văn hóa", "Kinh nghiệm đa môi trường giúp tôi phát hiện cơ hội đổi mới tốt hơn."),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "Điểm yếu" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("Hơi tò mò một chút :D ...", ""),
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
                ("Hơi tò mò một chút :D ...", ""),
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
    fn role_hobbies_title(&self) -> &'static str { "Sở thích" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(Từ nhỏ tôi đã yêu thích vẽ, hội họa và điêu khắc, và tôi cũng dạy những điều này cho các con của mình)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Nhiếp ảnh", "gettyimages"),
            ("Vẽ acrylic", "Miami"),
            ("Làm gốm", "Budapest / London"),
            ("Du lịch, leo núi", ""),
            ("Thiên văn học", ""),
            ("Làm vườn", ""),
            ("Ẩm thực", ""),
            ("Tự động hóa nhà ở", ""),
            ("Huýt sáo", "Vài năm gần đây tôi mới học huýt sáo. Thỉnh thoảng tôi vẫn huýt sáo. Xin lỗi nhé."),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "Đây là ứng dụng PWA — bạn có thể lưu từ trình duyệt lên màn hình chính điện thoại như một ứng dụng gốc"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "Tệp PDF này được tạo bằng ứng dụng web này. (c) 2006 Finta István và GitHub Copilot cùng hợp tác."
    }
}
