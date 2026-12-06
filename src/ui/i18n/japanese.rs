use super::UiI18n;

pub struct JapaneseUi;

impl UiI18n for JapaneseUi {
    fn tab_profile(&self) -> &'static str { "プロフィール" }
    fn tab_filter(&self) -> &'static str { "フィルター" }
    fn tab_display(&self) -> &'static str { "表示" }

    fn profile_name(&self) -> &'static str { "István Finta" }
    fn profile_subtitle(&self) -> &'static str { "機械工学修士、ロボティクス＆情報工学" }
    fn profile_title(&self) -> &'static str { "ソフトウェアエンジニア" }
    fn profile_location(&self) -> &'static str { "オーストリア" }
    fn profile_email(&self) -> &'static str { "istvan_finta@yahoo.com" }
    fn profile_phone_hu(&self) -> &'static str { "+36 70 343 9517" }
    fn profile_phone_at(&self) -> &'static str { "+43 677 618 23243" }

    fn section_skills(&self) -> &'static str { "技術スキル" }
    fn section_countries(&self) -> &'static str { "国" }
    fn section_languages(&self) -> &'static str { "語学力" }
    fn section_companies(&self) -> &'static str { "企業" }
    fn section_certificates(&self) -> &'static str { "資格" }
    fn filter_select_all(&self) -> &'static str { "すべて選択" }
    fn filter_clear_all(&self) -> &'static str { "すべて解除" }

    fn section_job_roles(&self) -> &'static str { "職種" }
    fn section_projects(&self) -> &'static str { "プロジェクト" }
    fn section_tools(&self) -> &'static str { "ツール" }
    fn section_project_experience(&self) -> &'static str { "プロジェクト経験" }

    fn section_main_chars(&self) -> &'static str { "主な特徴" }
    fn role_achievements_title(&self) -> &'static str { "主な実績" }
    fn digital_skills_title(&self) -> &'static str { "デジタルスキル" }
    fn digital_skills_text(&self) -> &'static str {
        "包括的。\n\n\
         OS: Windows、Debian Linux、iOS、Android、OSX、VxWorks、...\n\
         開発ツール、メイクファイル、コンパイラ（C、C#、C++、少しのRust、...）、\
         インタプリタ（Python、...）、テキストエディタ（nano、kate、MS Code、...）\n\
         MS Office、Word、Excel、...（Libre Office等も）、ブラウザ、Webアプリケーション、\
         クラウドプロバイダ（Vultr、Oracle、...）\n\
         グラフィックスアプリケーション、OpenSCAD（3Dデザイナー）、Eagle（回路設計）、\
         Gimp、スクリーンショットツール、写真加工ツール、...\n\
         基本的なAI知識、高度なDLT（分散台帳技術）の知識、Stellarネットワーク、\
         スマートコントラクト、...基本的なWeb開発、HTML5、CSS、JavaScript、\
         少しのReact、少しのNodeJS、...\n\n\
         アプリケーション、プログラミング言語、オペレーティングシステムを素早く習得します。"
    }
    fn role_achievements(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("Test.NETテスト開発フレームワーク",
             "後にBoschからVectorに売却。"),
            ("SK24ランプ切替カード同期",
             "交通制御ランプ切替カードの内部プロセスを電力網の正弦波にリアルタイム同期。"),
            ("Vortexledgerコンセプト",
             "物々交換に基づくオープン台帳と経済のコンセプト。"),
        ]
    }

    fn display_nothing_selected(&self) -> &'static str { "フィルタータブで項目を選択すると、ここに詳細が表示されます。" }

    fn item_label(&self, key: &str) -> &'static str {
        match key {
            // Skills
            "c_embedded" => "C（組込み）",
            "c_win_gui" => "C（Windows/GUI）",
            "cpp_win_gui" => "C++（Windows/GUI）",
            "cpp_linux_server" => "C++（Linux/サーバー）",
            "csharp" => "C#",
            "sql" => "SQL",
            "rust" => "Rust / WebAssembly",
            "cryptocurrencies" => "暗号通貨 / Open Ledger",
            "multimedia" => "マルチメディアプログラミング",
            "system_design" => "システム設計",
            "project_management" => "プロジェクト管理",
            "test_management" => "テスト管理",
            "automated_testing" => "自動テスト",
            "manual_testing" => "手動テスト",
            "erp" => "ERPシステム",
            "administration" => "システム管理",
            "leading" => "リーダーシップ",
            "auto_test_dev" => "自動テスト開発",
            // Countries
            "hungary" => "ハンガリー",
            "germany" => "ドイツ",
            "austria" => "オーストリア",
            "usa" => "Florida, US",
            // Languages
            "lang_hungarian" => "ハンガリー語",
            "lang_german" => "ドイツ語",
            "lang_english" => "英語",
            // Companies
            "mol" => "MOL AG（1993）",
            "bako" => "Bäko-Hungaria（1993）",
            "teamcom" => "Teamcom（1995–2001）",
            "vilati" => "Vilati（2001–2005）",
            "mediso" => "Mediso（2005）",
            "bosch" => "Bosch（2005–2010）",
            "porsche" => "Porsche Informatik（2010–2016）",
            "sigmatek" => "Sigmatek（2016）",
            "bitnok" => "Bitnök（2011–2024.05.08）",
            "telekom" => "Telekom（2022–2024）",
            "freelancer" => "フリーランス（2024–2025）",
                        "vortexledger" => "Vortexledger (2018–)",
            // Certificates
            "cert_diploma" => "大学卒業証書",
            "cert_pm" => "PM資格（PMCC）",
            "cert_sql" => "データベース＆SQL基礎",
            "cert_js" => "JavaScript資格",
            "cert_ai" => "AIエージェントプログラミング",
            "cert_driving" => "高度運転技術",
            "cert_scrum" => "Scrum",
            "cert_istqb" => "ISTQBセミナー",
            "cert_presentation" => "プレゼンテーション技法",
            "cert_access" => "MS Access 2003（中級）",
            "cert_canoe" => "CANoe基礎",
            "cert_dotnet" => ".NET、C#コース",
            "cert_moderation" => "モデレーション — 基礎",
            "cert_daf" => "外国語としてのドイツ語",
            "cert_germanistik" => "国際ドイツ語研究サマーセメスター",
            // Workplaces (Sankey)
            "wk_mol" => "MOL AG（1993）",
            "wk_bako" => "Bäko-Hungaria（1993）",
            "wk_teamcom" => "Teamcom（1995–2001）",
            "wk_vilati" => "Vilati（2001–2005）",
            "wk_mediso" => "Mediso（2005）",
            "wk_bosch" => "Bosch（2005–2010）",
            "wk_porsche" => "Porsche Informatik（2010–2016）",
            "wk_sigmatek" => "Sigmatek（2016）",
            "wk_bitnok" => "Bitnök（2011–2024.05.08）",
            "wk_telekom" => "Telekom（2022–2024）",
            "wk_freelancer" => "フリーランス（2024–2025）",
                        "wk_vortexledger" => "Vortexledger (2018–)",
            // Job roles (Sankey)
            "jr_admin" => "管理者",
            "jr_sw_dev" => "ソフトウェア開発者, アーキテクト",
            "jr_dept_head" => "部門長, システムアーキテクト",
            "jr_tester" => "テスター",
            "jr_test_mgr" => "テストマネージャー",
            "jr_test_dev" => "テスト開発者",
            "jr_project_mgr" => "プロジェクトマネージャー",
            "jr_tutor" => "個人教師",
                        "jr_idea_creator" => "アイデア創案者",
            "jr_investor" => "投資家",
            "jr_trader" => "トレーダー",
            "jr_moderator" => "モデレーター",
            // Projects (Sankey)
            "pj_labor" => "研究所",
            "pj_erp_system" => "ERPシステム",
            "pj_db_finance" => "Deutsche Bank住宅ローン",
            "pj_cwl_kwg" => "C&L Deutsche Revision KWG Novelle",
            "pj_authors_dream" => "Author's Dream",
            "pj_citibank" => "Citibankマネーロンダリング対策",
            "pj_junction" => "交差点制御ツール",
            "pj_btc5000" => "BTC5000",
            "pj_sk24" => "SK24",
            "pj_ocit" => "OCIT",
            "pj_debrecen" => "デブレツェン",
            "pj_medical" => "医療画像処理",
            "pj_car_body" => "自動車ボディコンピュータ",
            "pj_dcdc" => "DC/DCコンバータ",
            "pj_erp_bosch" => "ERP／リソース計画",
            "pj_test_designer" => "TestDesigner",
            "pj_test_net" => "Test.NET",
            "pj_truck_body" => "トラックボディコンピュータ",
            "pj_test_tools" => "テストツール改善",
            "pj_window_lifter" => "パワーウィンドウ",
            "pj_contract" => "契約（Auftrag）",
            "pj_asanet" => "ASA-Net",
            "pj_lynx" => "Lynx",
            "pj_sms_email" => "SMS-eMail",
            "pj_customer_cards" => "カスタマーカード",
            "pj_e_billing" => "電子請求",
            "pj_mein_auto" => "Mein-Autoアプリ",
            "pj_mobil_car" => "モバイル車両受入",
            "pj_supplier_inv" => "仕入先請求書管理",
            "pj_prufloader" => "Prüfloader.NET",
            "pj_vortexledger" => "Vortexledger",
            "pj_georoute" => "GIS GeoRoute",
            "pj_ref1" => "Open Ledger指導（ハンガリー語）",
            "pj_ref2" => "暗号通貨指導（英語）",
                        "pj_phase1_genesis" => "ビットコイン創世記",
            "pj_phase2_altcoins" => "NXT、NEM、Horizon",
            "pj_phase3_iota" => "IOTA創設期",
            "pj_phase4_rwa" => "Curtly、Byteball、RWA",
            "pj_phase5_space" => "Vortexledger創世記",
            "pj_phase6_stellar" => "Stellar Soroban と ZSOZSO",
            // Expertise (Sankey)
            "ex_admin" => "管理",
            "ex_c_win" => "C win/GUI",
            "ex_c_embedded" => "C 組込み",
            "ex_cpp_win" => "C++ win/GUI",
            "ex_cpp_linux" => "C++ linux/サーバー",
            "ex_csharp" => "C#",
            "ex_sql" => "SQL",
            "ex_multimedia" => "マルチメディアプログラミング",
            "ex_system_design" => "システム設計",
            "ex_project_mgmt" => "プロジェクト管理",
            "ex_leading" => "リーダーシップ",
            "ex_manual_test" => "手動テスト",
            "ex_auto_testing" => "自動テスト",
            "ex_auto_test_dev" => "自動テスト開発",
            "ex_test_mgmt" => "テスト管理",
            // Main Characteristics
            "mc_strengths" => "強み",
            "mc_weaknesses" => "弱み",
            "mc_achievements" => "主な実績",
            "mc_countries" => "国",
            "mc_languages" => "語学力",
            "mc_certificates" => "資格",
            "mc_digital_skills" => "デジタルスキル",
            "mc_hobbies" => "趣味",
            // Tools
            "tl_visual_studio" => "Visual Studio",
            "tl_ms_office" => "MS Office（Excel、Word、Access）",
            "tl_clearcase" => "IBM ClearCase",
            "tl_clearquest" => "IBM ClearQuest",
            "tl_doors" => "IBM Doors",
            "tl_isystem" => "iSYSTEMデバッガ",
            "tl_dspace" => "dSPACEテストタワー",
            "tl_ni_teststand" => "NI TestStand",
            "tl_ni_cvi" => "NI LabWindows/CVI",
            "tl_agilent" => "Agilent計測器",
            "tl_opentest" => "OpenTest（Bosch/Vector）",
            "tl_authors_dream" => "Author's Dream",
            "tl_authorware" => "Macromedia Authorware",
            "tl_python" => "Python",
            "tl_snow" => "ServiceNow（SNOW）",
            "tl_keil" => "Keilコンパイラ",
            "tl_cosmic" => "Cosmic Cコンパイラ",
            "tl_gnu_cc" => "GNU C/C++ツールチェーン",
            "tl_tornado" => "Wind River Tornado IDE",
            "tl_java_sdk" => "Sun Java SDK",
            "tl_structured_text" => "Structured Text / LASAL",
            "tl_node_js" => "Node.js",
                        "tl_digital_skills" => "幅広いデジタルスキル",
            _ => "",
        }
    }

    fn item_hint(&self, key: &str) -> &'static str {
        match key {
            "c_embedded" => "交通システムおよび車載ECU向けマイコンファームウェア",
            "c_win_gui" => "CによるWindowsデスクトップアプリケーション",
            "cpp_win_gui" => "C++によるWindows GUIアプリケーション",
            "cpp_linux_server" => "C++によるLinuxサーバーサイド開発",
            "csharp" => "C#（.NET） — テストツール、ERP、Prüfloader",
            "sql" => "データベースクエリ、ストアドプロシージャ",
            "rust" => "Rust + Dioxus + WebAssemblyによるWebアプリ",
            "cryptocurrencies" => "DLT、暗号通貨、Stellar Network、オープンレジャーの概念",
            "multimedia" => "マルチメディアおよびインタラクティブプレゼンテーション",
            "system_design" => "交通制御のためのアーキテクチャおよびシステム設計",
            "project_management" => "チームリーダーおよびプロジェクト管理",
            "test_management" => "テスト戦略、計画、レポート",
            "automated_testing" => "自動HW/SWテスト開発",
            "manual_testing" => "機能テストおよび回帰テスト",
            "erp" => "企業リソース計画システム",
            "administration" => "システムおよびネットワーク管理",
            "leading" => "Vilati — ソフトウェア開発部門のリーダーシップ",
            "auto_test_dev" => "Bosch — 自動テストツール開発",
            "hungary" => "Vilati、Mediso、MOL、Bäko-Hungaria、Bitnök、Telekom",
            "germany" => "Teamcom、Bosch",
            "austria" => "Porsche Informatik、Sigmatek",            "usa" => "フリーランス",            "lang_hungarian" => "母語",
            "lang_german" => "かつて会話レベル、長期間未使用",
            "lang_english" => "基本会話、技術文献、メール、チャット",
            "mol" => "研究所システム管理",
            "bako" => "ERPシステム管理",
            "teamcom" => "金融マルチメディアソフト — Deutsche Bank、Citibank、C&L",
            "vilati" => "交差点制御、組込みC、部門リーダー",
            "mediso" => "医療画像処理",
            "bosch" => "車載ECU開発＆テスト — ボディコンピュータ、パワーウィンドウ",
            "porsche" => "ディーラー管理システム — C++ Linux/Windows、SQL",
            "sigmatek" => "Prüfloader.NET — 産業用テストツール（C#）",
            "bitnok" => "ブロックチェーンプロジェクト管理 — VortexLedger",
            "telekom" => "GIS / GeoRoute管理",
            "freelancer" => "フリーランス参考作品\nsuperprof.hu, superprof.com",
                        "vortexledger" => "分散型中央銀行 — ZSOZSO, CYBERFORINT",
            "cert_diploma" => "工学学位",
            "cert_pm" => "プロジェクト管理資格 — PMCC",
            "cert_sql" => "データベースおよびSQL基礎コース",
            "cert_js" => "JavaScript開発資格",
            "cert_ai" => "AIエージェントプログラミングコース",
            "cert_driving" => "安全のための高度運転技術",
            "cert_scrum" => "Scrum — PORSCHE社内コース",
            "cert_istqb" => "ISTQBセミナー — Bosch社内コース",
            "cert_presentation" => "プレゼンテーション技法 — Develorコース",
            "cert_access" => "MS Access 2003（中級） — Controll Training",
            "cert_canoe" => "CANoe基礎 — VECTOR",
            "cert_dotnet" => ".NET、C#コース — BME",
            "cert_moderation" => "モデレーション — 基礎 — Bosch社内",
            "cert_daf" => "外国語としてのドイツ語 — フリードリヒ・シラー大学イェーナ（TEMPUS奨学金）",
            "cert_germanistik" => "国際ドイツ語研究サマーセメスター — FSUイェーナ",
            // Workplace hints
            "wk_mol" => "研究所システム管理",
            "wk_bako" => "ERPシステム管理",
            "wk_teamcom" => "金融マルチメディアソフト — Deutsche Bank、Citibank、C&L",
            "wk_vilati" => "交差点制御、組込みC、部門リーダー",
            "wk_mediso" => "医療画像処理",
            "wk_bosch" => "車載ECU開発＆テスト — ボディコンピュータ、パワーウィンドウ",
            "wk_porsche" => "ディーラー管理システム — C++ Linux/Windows、SQL",
            "wk_sigmatek" => "Prüfloader.NET — 産業用テストツール（C#）",
            "wk_bitnok" => "ブロックチェーンプロジェクト管理 — VortexLedger",
            "wk_telekom" => "GIS / GeoRoute管理",
            "wk_freelancer" => "フリーランス参考作品",
                        "wk_vortexledger" => "分散型中央銀行 — ZSOZSO, CYBERFORINT",
            // Job role hints
            "jr_admin" => "MOL、Bäko-Hungaria、Telekom",
            "jr_sw_dev" => "Teamcom、Vilati、Mediso、Bosch、Porsche、Sigmatek",
            "jr_dept_head" => "Vilati — OCIT、デブレツェン",
            "jr_tester" => "Bosch、Porsche Informatik",
            "jr_test_mgr" => "Bosch — トラックボディコンピュータ、テストツール",
            "jr_test_dev" => "Bosch — パワーウィンドウ、トラックボディコンピュータ",
            "jr_project_mgr" => "Bitnök — Vortexledger",
            "jr_tutor" => "フリーランス — superprof.hu, superprof.com",
                        "jr_idea_creator" => "Bitnök — Vortexledger",
            "jr_investor" => "Bitnök — Vortexledger",
            "jr_trader" => "Bitnök — Vortexledger",
            "jr_moderator" => "Vortexledger",
            // Project hints
            "pj_labor" => "MOL AG — 研究所システム",
            "pj_erp_system" => "Bäko-Hungaria — 企業リソース計画",
            "pj_db_finance" => "Teamcom — Deutsche Bank住宅ローン",
            "pj_cwl_kwg" => "Teamcom — C&L Deutsche Revision",
            "pj_authors_dream" => "Teamcom — マルチメディアエディタ",
            "pj_citibank" => "Teamcom — マネーロンダリング対策",
            "pj_junction" => "Vilati — 交差点制御",
            "pj_btc5000" => "Vilati — 交通コントローラ",
            "pj_sk24" => "Vilati — ランプ切替カード、リアルタイム同期",
            "pj_ocit" => "Vilati — 部門リーダー、OCIT規格",
            "pj_debrecen" => "Vilati — 部門リーダー、デブレツェンプロジェクト",
            "pj_medical" => "Mediso — 医療画像処理",
            "pj_car_body" => "Bosch — 自動車ボディコンピュータ、組込みC",
            "pj_dcdc" => "Bosch — DC/DCコンバータ、組込みC",
            "pj_erp_bosch" => "Bosch — リソース計画、C#",
            "pj_test_designer" => "Bosch — テスト設計ツール、C#",
            "pj_test_net" => "Bosch — テスト開発フレームワーク、C#",
            "pj_truck_body" => "Bosch — トラックボディコンピュータ、テスト管理",
            "pj_test_tools" => "Bosch — テストツール改善",
            "pj_window_lifter" => "Bosch — パワーウィンドウ、自動テスト",
            "pj_contract" => "Porsche — 契約管理、C++ Linux/Windows",
            "pj_asanet" => "Porsche — ASA-Net、C++ Linux/Windows",
            "pj_lynx" => "Porsche — Lynx、C++ linux/サーバー",
            "pj_sms_email" => "Porsche — SMS-eMail、C++ Linux/Windows",
            "pj_customer_cards" => "Porsche — カスタマーカード、C++ Linux/Windows",
            "pj_e_billing" => "Porsche — 電子請求、C++ Linux/Windows",
            "pj_mein_auto" => "Porsche — Mein-Autoアプリ、C++ linux/サーバー",
            "pj_mobil_car" => "Porsche — モバイル車両受入、C++ linux/サーバー",
            "pj_supplier_inv" => "Porsche — 仕入先請求書、C++ Linux/Windows",
            "pj_prufloader" => "Sigmatek — 産業用テストツール、C#",
            "pj_vortexledger" => "Bitnök — ブロックチェーンオープン台帳",
            "pj_georoute" => "Telekom — GIS/GeoRoute管理",
            "pj_ref1" => "フリーランス — ハンガリー人個人教師\nhttps://www.superprof.hu/udvozlom-open-ledger-tehat-nyitott-fokonyvek-kezelesere-tanitanam-magyarul-bitcointalk-org-egy-regi-tagja.html",
            "pj_ref2" => "フリーランス — アメリカでの個人教師\nhttps://www.superprof.com/help-you-cryptocurrency-world-any-questions-this-business-since-2011.html",
                        "pj_phase1_genesis" => "Bitnök — Bitcoinの発見、Greencoin PoWへの批評、マイニング https://bitcointalk.org/index.php?topic=54222.0",
            "pj_phase2_altcoins" => "Bitnök — NXT、NEM、Horizon（エストニアのブロックチェーン公証実験）",
            "pj_phase3_iota" => "Bitnök — IOTA Foundation創設メンバー、M2M決済、DAG",
            "pj_phase4_rwa" => "Bitnök — Curtly短縮ブロックチェーン、Byteball EMERALD と CHARM のRWAトークン",
            "pj_phase5_space" => "Vortexledger — Vortexledger構想、3+D、NASA Titan、金星生命、カイパーベルト",
            "pj_phase6_stellar" => "Vortexledger — Stellar Soroban、ZSOZSOユーティリティトークン、CYBERFORINT分散通貨 https://zsozso.info/pre-history.html",
            // Expertise hints
            "ex_admin" => "MOL、Bäko-Hungaria、Telekom",
            "ex_c_win" => "Teamcom、Mediso — Windowsデスクトップアプリケーション",
            "ex_c_embedded" => "Vilati、Bosch — マイコンファームウェア",
            "ex_cpp_win" => "Mediso、Porsche — C++ Windows GUI",
            "ex_cpp_linux" => "Porsche — C++ Linuxサーバー",
            "ex_csharp" => "Bosch、Sigmatek — .NETアプリケーション",
            "ex_sql" => "Porsche — データベース、ストアドプロシージャ",
            "ex_multimedia" => "Teamcom — インタラクティブ金融プレゼンテーション",
            "ex_system_design" => "Vilati — 交通制御システム設計",
            "ex_project_mgmt" => "Vilati、Bitnök — プロジェクト管理",
            "ex_leading" => "Vilati — ソフトウェア開発部門リーダーシップ",
            "ex_manual_test" => "Bosch、Porsche — 機能テストおよび回帰テスト",
            "ex_auto_testing" => "Bosch — 自動HW/SWテスト",
            "ex_auto_test_dev" => "Bosch — 自動テストツール開発",
            "ex_test_mgmt" => "Bosch — テスト戦略、計画、レポート",
            // Main Characteristics hints
            "mc_strengths" => "専門知識、リーダーシップ、問題解決力",
            "mc_weaknesses" => "ストレス管理と個人的な限界",
            "mc_achievements" => "Test.NET、SK24同期、Vortexledger",
            "mc_countries" => "ハンガリー、ドイツ、オーストリア、フロリダ米国",
            "mc_languages" => "ハンガリー語、ドイツ語、英語",
            "mc_certificates" => "学位、PM、SQL、JavaScript、AI、運転",
            "mc_digital_skills" => "包括的なデジタルスキル",
            "mc_hobbies" => "写真、絵画、陶芸、旅行など",
            // Tool hints
            "tl_visual_studio" => "Bosch、Vilati、Teamcom、Mediso",
            "tl_ms_office" => "Bosch — ドキュメント、計画",
            "tl_clearcase" => "Bosch — バージョン管理",
            "tl_clearquest" => "Bosch — バグ追跡",
            "tl_doors" => "Bosch — 要件管理",
            "tl_isystem" => "Bosch — マイコンデバッグ",
            "tl_dspace" => "Bosch — HiLテスト",
            "tl_ni_teststand" => "Bosch — 自動テスト",
            "tl_ni_cvi" => "Bosch — 半自動テスト",
            "tl_agilent" => "Bosch — パワーウィンドウテスト用計測器",
            "tl_opentest" => "Bosch — 自動テストツール（現Vector）",
            "tl_authors_dream" => "Teamcom — マルチメディアエディタ",
            "tl_authorware" => "Teamcom — Citibankマルチメディア",
            "tl_python" => "Bosch — TestDesignerスクリプト",
            "tl_snow" => "Telekom — ITSMチケット管理",
            "tl_keil" => "Vilati — C167マイコンコンパイラ",
            "tl_cosmic" => "Bosch — 車載マイコンコンパイラ",
            "tl_gnu_cc" => "Vilati — Linux上のOCITファームウェア",
            "tl_tornado" => "Vilati — VxWorksリアルタイム開発",
            "tl_java_sdk" => "Vilati — Java Native Interface",
            "tl_structured_text" => "Sigmatek — 産業用コントローラプログラミング",
            "tl_node_js" => "Bitnök — オープン台帳ツール",
                        "tl_digital_skills" => "Bitnök, Vortexledger — ブロックチェーンと経済全体にわたる幅広いデジタルスキル",
            _ => "",
        }
    }

    fn btn_generate_pdf(&self) -> &'static str { "PDF生成" }
    fn btn_export(&self) -> &'static str { "テキストをエクスポート" }
    fn filter_hint(&self) -> &'static str { "\u{26A0}\u{FE0F} ここから先、チェックした項目が表示タブの内容をフィルタリングします！会社の選択を変更すると、以下のチェックボックスは自動的にクリアされます。" }

    fn weaknesses_modal_text(&self) -> &'static str { "私についてもっと知りたいと思われましたら、お話しできる機会をいただければ幸いです。弱点を悪用される可能性があるため、公開は控えさせていただきます。これらの弱点をうまくカバーし、管理する方法を心得ています。訓練を受けたPMおよびモデレーターです。" }

    fn role_section_label(&self) -> &'static str { "役割" }
    fn role_label(&self, key: &str) -> &'static str {
        match key {
            "po" => "シニアオープンレッジャーアーキテクト",
            "szm" => "ソフトウェアエンジニア",
            "tm" => "テストマネージャー",
            "ca" => "家庭の父",
            "mt" => "個人教師",
            "ic" => "アイデアクリエイター / ミューズ",
            _ => "",
        }
    }
    fn role_title(&self, key: &str) -> &'static str {
        match key {
            "po" => "シニアオープンレッジャーアーキテクト",
            "szm" => "ソフトウェアエンジニア",
            "tm" => "テストマネージャー",
            "ca" => "家庭の父",
            "mt" => "個人教師",
            "ic" => "アイデアクリエイター / ミューズ",
            _ => "ソフトウェアエンジニア",
        }
    }
    fn role_target_title(&self) -> &'static str { "目標" }
    fn role_target_text(&self, key: &str) -> &'static str {
        match key {
            "po" => "経験豊富なソフトウェアエンジニアとして、プロダクトオーナーの役割において\
                豊富な製品・プロセス管理経験を活かすことを目指しています。顧客フィードバック分析、\
                アジャイル開発手法、システムレベルの思考を通じてユーザー体験の向上に貢献します。",
            "szm" => "10年以上の産業経験を持つソフトウェアエンジニアとして（特にC、C#、C++、SQL、\
                組込みシステム）、自身の知識と革新的な問題解決能力を発揮したいと考えています。\
                高品質なソフトウェアソリューションの開発を通じて雇用主の経済的成功に貢献しながら、\
                新技術の専門知識を継続的に拡大することを目標としています。",
            "tm" => "数十年のソフトウェア開発バックグラウンドを持ち、複雑なシステムにおける\
                テスト管理の豊富な経験があります。テストプロセスの計画、管理、自動化、および\
                品質保証をカバーする専門知識を持っています。手動テストと自動テストの\
                両方の方法論に精通しています。",
            "ca" => "将来の世代のために私たちの惑星を守り、彼らもまた成功した \
                人生を送り、自然や諸宇宙 ― 私たちの現実を賞賛し発見する機会を持てるようにすること。\
                そのために、技術革新、政治活動、コミュニティの協力など、利用可能な \
                すべてのツールを活用します。私たちの価値観を子供たちに伝えることが \
                大切です。",
            "mt" => "私は教師の家系の出身です。祖父のIstván FintaはMarosvásárhely（Târgu \
                Mureș）で学校視察を担当し、KisbárkányとBalatonakarattyaで教えていました — \
                彼の記憶はKisbárkányで今も大切にされています。父のIstván László Fintaは \
                金細工師であり、教師でもありました。父は母に金細工を教え、時には私を \
                膝の上に座らせて仕事を見学させてくれました — 小さな子供の頃からはんだ \
                付けやプレス機を使うこともできました。陶芸とアクリル画は、両親から \
                受け継ぎ子供たちに伝えた器用さのおかげで私の趣味になりました。 \
                読み書きを覆えたとき、叔母のÁgiのアルゴリズムに関する大学のノートを \
                読み、アルゴリズムに隠された可能性を楽しみ、これが将来の職業の基礎を \
                築きました。知識を伝えることの大切さ、そして意欲を持って学ぶ方法を \
                学びました。フロリダの前に、暗号通貨の分野で得た経験と知識を教育 \
                にも活用し、この世界の素晴らしく畠敬の念を抱かせる秘密に他の人々を \
                導くことを決意しました。",
            "ic" => "ある人は私を敏感すぎると言い、またある人は賢すぎると言いますが、実際に私は\
                本当に感受性が豊かです — 自分の問題やアイデアだけでなく、他の人の問題やアイデアにも。\
                何かがそのように私を捕らえると、内側で糸が走り始め、物事の本当の原因を探し、\
                無意識にその糸を通して世界を見始めます。後に、そのような分析は通常\
                結果をもたらします。時には数十年後に。",
            _ => "",
        }
    }
    fn role_strengths_title(&self) -> &'static str { "強み" }
    fn role_strengths(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "po" => &[
                ("製品＆プロセス管理",
                 "各種銀行・自動車システムの開発、サポート、最適化の経験。"),
                ("分析的思考",
                 "複雑なソフトウェア・ハードウェアレベルのプログラミング課題の解決。"),
                ("精密さと細部への注意",
                 "丁寧な作業と正確なドキュメント。"),
                ("協調とコミュニケーション",
                 "開発チームのリーダーおよび部門横断的な協力の経験。"),
                ("アジャイル環境",
                 "デジタルチャネルとアジャイル開発環境の知識。"),
            ],
            "szm" => &[
                ("ソフトウェア開発＆テスト",
                 "C、C++、C#の幅広い経験。リアルタイムシステム同期や自動テストフレームワーク開発を含む。"),
                ("システムレベルの思考",
                 "機械工学のバックグラウンドがハードウェアレベルのプログラミングと複雑なメカトロニクスシステムの理解を支える。"),
                ("プロジェクト管理＆リーダーシップ",
                 "ソフトウェア開発部門のリーダー、システムテスト調整、ScrumおよびISTQB方法論。"),
                ("技術の多様性",
                 "Linux、Windows、SQL、Web開発、DLTコンセプトに精通。"),
                ("問題解決",
                 "優れたデバッグとトラブルシューティング能力を持つ素早い学習者。"),
            ],
            "tm" => &[
                ("品質志向のアプローチ",
                 "最高の専門基準（ISTQB、Bosch社内基準）へのコミットメント。"),
                ("積極的な問題解決",
                 "体系的で粘り強い根本原因分析、最適な解決策や妥協点の発見。"),
                ("プロトタイプ＆フレームワーク",
                 "テスト自動化のための社内テストフレームワーク（例：Test.NET）の設計と実装。"),
                ("現実的なテスト戦略",
                 "計画段階でのテスト環境検証とテスト結果生成タイムラインの整合。"),
            ],
            "ca" => &[
                ("忍耐力",
                 "目標達成に向けた粘り強く決意のある取り組み。"),
                ("他者への理解",
                 "家族やコミュニティのメンバーへの共感と受容。"),
                ("深い人間性",
                 "人間的価値の尊重と調和のとれた共存の追求。"),
                ("妥協の姿勢と創造性",
                 "柔軟な思考と日常の課題に対する創造的な解決策の探求。"),
                ("視覚的感覚、空間認識、美的感性",
                 "美しさと形への感性、それは趣味の活動にも反映されています。"),
            ],
            "mt" => &[
                ("最先端技術を追跡した経験",
                 "高校の教師（物理学者György Marxの息子、László Marx）が意識的に私の注意を \
                 最先端技術に向けました。以来、情報技術の発展を意識的に追っています。 \
                 1983年にはKaffka Margit高校で情報技術を教えていました。HT1080Z（TRS80の \
                 ハンガリー版）向けBasic/Z80マシンコード。2011年から新興のフィンテック業界を \
                 追っています。その時、実名のエンジニアとしてこのテーマを追跡・リードする \
                 ことを決意し、主にifintaおよびifinta66の名前で発表しました。"),
                ("忍耐と共感",
                 "各学生の学習ペースへの適応。"),
                ("実践的なアプローチ",
                 "実践的な演習と実例に焦点を当てた指導。"),
                ("コミュニケーション能力",
                 "複雑な技術概念の明確でわかりやすい説明。"),
            ],
            "ic" => &[
                ("感受性、創造性、忍耐力",
                 "問題やアイデアに敏感で、創造的な解決策を探し、目標に向かって粘り強く取り組みます。"),
                ("忍耐と共感",
                 "他の人の問題やアイデアを理解する方法を見つけ、協力して — または一人で — 解決策を生み出します。"),
                ("工学学位、ツールセット、実践的アプローチ",
                 "機械工学の学位と深い電子工学・ITの専門知識、幅広いツールの知識により、複雑な問題に実践的な解決策を見つけることができます。"),
                ("コミュニケーション能力",
                 "複雑な概念をシンプルで理解しやすい方法でアプローチ。ドキュメンテーションの役割を尊重し、異なる文化のニーズを理解します。"),
                ("ラジカルな技術の知識と実践的応用",
                 "時には、ボードをきれいに拭いてからでないと問題を明確に描けません。誰かが細部に苦労している間、私はゴルディアスの結び目のことも考えます。"),
                ("多様な文化的背景、複数の視点、チームワーク",
                 "東洋文化、芸術、ヨーロッパ、アメリカ — 非常に異なる環境からの経験は、新しいものを見つけるために不可欠です。"),
            ],
            _ => &[],
        }
    }
    fn role_weaknesses_title(&self) -> &'static str { "弱み" }
    fn role_weaknesses(&self, key: &str) -> &'static [(&'static str, &'static str)] {
        match key {
            "pm" => &[
                ("ちょっと気になる :D ...", ""),
                // ("同僚を信頼しすぎる…",
                //  "…誰かが引き受けた仕事を果たしていないことに気づくのが遅すぎることがあり、その時点では修正が \
                //  難しくなります。これはチームの士気も損ないます。そのため、綿密な計画、あらゆる場面でのピアレビュー \
                //  の適用、えこひいきなしの品質と正確さの要求など、プロジェクト管理ツールを使うよう心がけています。 \
                //  リベラルで偏見のない、弱さを受け入れ、適切な補償を見つけることができる、助け合いの精神を持つ \
                //  私の性格がこれに役立っています。"),
                // ("同僚を支援しすぎる。",
                //  "一部の人はこれを利用する傾向があり、それが私のバランスを崩します。良くありません。そのような場合、 \
                //  上級管理職のサポートとアドバイスを求め、受け入れることを知っています。マイクロマネジメントの \
                //  ツールセットを避けるよう努めています。"),
            ],
            _ => &[
                ("ちょっと気になる :D ...", ""),
                // ("ストレス下での基本的な性質はフリーズすること",
                //  "3つのストレスタイプの中で、私はプレッシャーを受けるとフリーズし、まともに考えることすら \
                //  できなくなるタイプです。これを変えようとし、ストレスを避けるためのテクニックを持って \
                //  います：入念な先見的計画、TODOリスト、リラクゼーション、休憩、規則的な生活、 \
                //  食事と休息——ただし、これらは正確に守る必要があり、この基盤が崩れる期間は2〜3日を \
                //  超えてはいけません。超えると、健康を回復するのに約1ヶ月かかります。人生の中で \
                //  これを悪用した人もいましたので隠していましたが、最近はこの点で変わり始めています。 \
                //  勤勉なタイプにはなりませんでしたが、時々プレッシャーに対して言葉で攻撃的に \
                //  反応することを自分に許し、それが数分で助けになります。落ち着いて、声を \
                //  低くし、再び考えることができます。"),
                // ("恥ずかしくなる、時に怒る、誰かに笑われると…",
                //  "…特に、屈辱的かもしれない状況で無力な時に。愚かさと悪意が組み合わさると非常に怒りを覚えます。 \
                //  より強い人がより弱い人にこれをする時も同じことを感じますが、その場合は反応を飲み込みません—— \
                //  時に軽率に、力の優位に逆らってでも介入します。常に正しいとは限りませんが、後で鏡を見ることが \
                //  できます。"),
                // ("誰かに笑われると怒る…",
                //  "…特に、屈辱的かもしれない状況で無力な時に。愚かさと悪意が組み合わさると非常に怒りを覚えます。 \
                //  より強い人がより弱い人にこれをする時も同じことを感じますが、その場合は反応を飲み込みません—— \
                //  時に軽率に、力の優位に逆らってでも介入します。常に正しいとは限りませんが、後で鏡を見ることが \
                //  できます。"),
                // ("品質の限界がどこにあるか分からない。",
                //  "やりすぎます。計画を立て、複数のバージョンを作り、段階的に開発するよう心がけています——休憩を挟んで。 \
                //  フィードバックを非常に真剣に受け止めますが、時に真剣すぎます :D フィードバックに落胆して何かを \
                //  何年も放棄することもあります。人生に多くの糸があるので、合理的に休憩を入れ、本当に役立つ \
                //  フィードバックを待つこともできます。"),
                // ("全員が自分と同じことを知っていると思ってしまう。",
                //  "物事を早く説明しようとしすぎます。加速し、相手が適時に合図しないと話の筋を見失います。 \
                //  訓練されたモデレーターなので、これを避けようとしていますが、時に速すぎることがあります—— \
                //  学んだテクニックがこれを避けるのに役立ちます。確認の質問もし、先に進むために必要な \
                //  フィードバックを得ます。忍耐強くスピードを落とし、相手が理解できるアプローチを選ぶことが \
                //  できます。必要なら止まります。"),
            ],
        }
    }
    fn role_hobbies_title(&self) -> &'static str { "趣味" }
    fn role_hobbies_intro(&self) -> &'static str {
        "(子供の頃からデッサン、絵画、彫刻に魅了されており、これを子供たちにも教えています)"
    }
    fn role_hobbies(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("写真撮影", "gettyimages"),
            ("アクリル画", "Miami"),
            ("陶芸制作", "ブダペスト / ロンドン"),
            ("旅行、ハイキング", ""),
            ("天文学", ""),
            ("ガーデニング", ""),
            ("ガストロノミー", ""),
            ("ホームオートメーション", ""),
            ("口笛", "ここ数年で口笛を吹くことを覚えました。時々吹いています。ごめんなさい。"),
        ]
    }
    fn pwa_hint(&self) -> &'static str {
        "これはPWAアプリです \u{2014} ブラウザからスマートフォンのホーム画面に保存して、ネイティブアプリのように使用できます"
    }
    fn pdf_footer_title(&self) -> &'static str {
        "このPDFはこのWebアプリケーションで作成されました。(c) 2006 Finta István & GitHub copilot cowork."
    }
}
