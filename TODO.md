# todo:

## The content should be changed, extended:
- a cetlikét is előkeresni - onnan is checkbox ötleteket integrálni. PDF-en jelenjen meg tönören apróbetűvel a sok checkbox...
- A robot által generált tartalmak javítása, átfogalmazása. Túl robotos pár apróság, mint például a célkitűzés és a főbb erősségek
tanár - a superprof-os ajánlásokból erősségek, PORSCHE ajánlásból erősségek - ránézni az Amerikaira is, lehet-e valamit kezdeni vele, akár utalni rá, vagy ideirányítani azt a felületet

erősségek:
- kitartó, szisztematikus munkavégzés
- leások a probléma, tudás gyökeréig (mindig egyszerű és általában így javítható-használható a leggazdaságosabban)
- didaktikus hozzáállás a kommunikációban, egyszerűségre törekvés
- mély emberség (de nagyon fel tudok háborodni butaságot, rövidlátást, előítéleteket, embertelenségeket tapasztalva - főleg, ha mindez kombinálódik)
- több szálon fut, több lábon áll az életem
- superprof-os linkek azoknak, akik nem értik, amit küldök ( Ferinél bevált :D )

A "célkitűzés"-t: robotlanítani, az elosztott jegybankot betenni (Open Ledger - PO)

role:

A PO-ra kihegyezni a Bitnök-ös időszakot. Kibontani évekre, projektekre (Greencoin - kritikám a Bitcoin irányába, magam definiáltam a célokat, PeerCoin és Justin Sun (manapság TRX, Poloniex, ...), NXT (ejtsd: next) P2PNRC máig futó projekt, hatással van a politikára, örülök NEM (New Economical Movement - Keleti, talán Japán fejlesztésű ledger 35M volt belőle, de korán kiszálltam), early IOTA (a robotok pénze, ebből is kiszálltam mert benfentes kereskedést tapasztaltam, és etikailag nem fogadtam ezt el emiatt), 

végignézni a Coin-okat, Helium, ... és írni mit tettem velük
kutatási fázis. befektetőket keresek...

gyengéim:
- stresszben én a blokkolós típus vagyok (éppezért tervezek, todo-t készítek (hajnali munka - egyedül. ötleteléssel), pihenőket iktatok közbe, elvonulok olyankor máshová (vannak akik ezt félreértik - berágtam rá, felkaptam a vizet... de nem. leblokkolok és képtelen vagyok gondolkodni. Lenyugszom (zibi-zabi olyankor segít, de meghízok rettentően) és esnek be a gondolatok), ... hogy ne kerüljek stresszbe. Nálam a presszionálós management nem jön be, legfeljebb belebetegedhetek, de ez az emberek harmadára éppúgy igaz - háromféle stressz-típus létezik a világban és se kevesebb, se több (a szorgos (a szerencsés), az agresszív (Mr. Trump) és a leblokkolós (mint én, meg pár barátom))
- nem szeretek szerepelni (szeretnék, na ja, de nem az a típus vagyok itt sem - nem vagyok magamutogató, legfeljebb irigykedek - de ott azok a szerencsések, akik a stresszben a szorgosak (vagy akik agresszívvá válnak = Mr. Trump)
- gyenge a marketing-ben a jártasságom, tehetségem - nem tudom jól eladni magam (de hallgatok a kritikára, azt komolyan veszem, és képes vagyok változni, változtatni)
- rosszkor lépek - gyorsabb vagyok, mint a market (a valós reakciója a market-nek jóval később következik be - előre látom a problémát/lehetőséget). De ezért vagyok jó "..."(google) befektető/invesztor/ötletgazda - jó kontroll mellett.
- "lassú" vagyok, mert érteni szeretném, amit teszek, akár a user-t is érteni akarom - túl minőségi megoldást akarok szállítani - a jó kontroll ezt szűrni/korlátozni tudja
- a fejlesztés elején elgubancolom a kódot, tudom - de kicsi később megtalálom, amit keresek és rendezem azt (manapság mindkettőben az AI (copilot) van a segítségemre

## simple steps:

# for dev's:

The architecture and critical logic of this project are the results of human-led AI-assisted engineering. This unique workflow ensures industrial-grade reliability and accelerated deployment.

## Architecture

The application targets **PWA (Progressive Web App) only** — all code compiles to WebAssembly and runs in the browser. The single `web` feature is the default. User selections are persisted in `localStorage`.

```
src/
├── main.rs                  # Entry point — Dioxus web launch
├── i18n.rs                  # Language enum (EN, HU, DE, FR, FI, ES, EL, IT)
└── ui/
    ├── mod.rs               # App component root — manages state & auto-save
    ├── view.rs              # Main layout: header, tabs, content, tab bar
    ├── state.rs             # Global state management & localStorage persistence
    ├── pdf.rs               # PDF generation — builds styled HTML & triggers print
    ├── tabs/
    │   ├── mod.rs           # Tab enum (Profile, Display, Filter)
    │   ├── profile.rs       # Language selector, role selector (Software Engineer / Project Owner / Test Manager)
    │   ├── display.rs       # Shows selected items: skills, companies, roles, tools, projects, characteristics
    │   └── filter.rs        # Checkbox filters for all categories; QR code; CACHE_NAME display
    └── i18n/
        ├── mod.rs           # UiI18n trait & factory function
        ├── english.rs       # EN translations
        ├── hungarian.rs     # HU translations (default)
        ├── german.rs        # DE translations
        ├── french.rs        # FR translations
        ├── finnish.rs       # FI translations
        ├── spanish.rs       # ES translations
        ├── greek.rs         # EL translations
        └── italian.rs       # IT translations

(root — static files and build tooling)
├── sw.js                    # Base Service Worker — offline caching, update detection
├── manifest.json            # PWA manifest (name: "Istvan Finta - Profil", theme: #17a2b8)
├── index.html               # PWA meta tags, SW registration, update banner
├── favicon.ico              # Browser tab icon (32×32)
├── icon-192.png             # PWA icon 192×192 (maskable)
├── icon-512.png             # PWA icon 512×512 (maskable)
├── icon.svg                 # Scalable vector icon
├── photo.png                # Profile photo (290×290)
├── bundle_sw.js             # Node.js bundling script — creates offline PWA deployment
└── build.sh                 # Build pipeline: stamp CACHE_NAME → dx build → copy statics → bundle
```

### Dependencies

| Crate | Purpose |
|-------|---------|
| `dioxus` 0.7 | Web UI framework (WASM) |
| `serde` + `serde_json` | State serialization (localStorage) |
| `web-sys` | Browser APIs (Storage, Window) |
| `qrcode` | SVG QR code generation |

### Service Worker Update Strategy

The SW (`sw.js`) handles offline caching and version management:

- **`index.html`** registers the SW with `updateViaCache: 'none'`
- A polling loop calls `reg.update()` every 10 seconds
- When a new SW activates, it posts `__PROFIL_SW_UPDATED` to clients
- The update banner shows "A new version is available" with a Refresh button (no auto-reload)
- **`CACHE_NAME`** is stamped by `build.sh` (e.g. `profil-20250308.1430-a1b2c3d4`)
- The SW uses runtime caching: network-first for navigation, cache-first for hashed assets
- iOS re-activation is distinguished from genuine updates to avoid reload loops

### Bundled Offline Deployment (bundle_sw.js)

For GitHub Pages and similar static hosting, `bundle_sw.js` creates a fully
self-contained deployment from the build output. The result is just two
physical files: `index.html` and `sw.js`.

**How it works (JSON-in-HTML mode, `-j` flag):**

1. All files are gzip-compressed and base64-encoded
2. A bootloader `index.html` is generated that registers the SW and shows a
   loading spinner
3. The actual app `index.html` is itself gzip+base64 encoded and embedded in
   the bootloader — it contains all the asset entries
4. On SW `install`, assets are decoded from the embedded JSON map and stored
   in CacheStorage
5. On `activate`, the SW intercepts all fetch requests and serves from cache
6. PWA metadata (manifest, icons) is embedded as data URIs in the bootloader
   so PWA install works even before the SW activates

**Modifier flags:**

| Flag | Purpose |
|------|---------|
| `-j` | JSON-in-HTML bundling (assets embedded in SW) |
| `-dioxus` | SPA routing — all navigation → `index.html` (no multi-page resolution) |
| `-logging` | Injects log ring buffer + forwarding into SW |
| `-raw` | Copy manifest/icons as physical files instead of embedding as data URIs |

**Build pipeline (`build.sh`):**

```bash
# 1. Stamp CACHE_NAME with date+time+commit into sw.js and filter.rs
# 2. dx build --release
# 3. Copy root static files (sw.js, photo.png, icons, manifest.json) into build output
# 4. Run: node bundle_sw.js -j -dioxus -logging <build-output> deploy profil
# 5. Output: deploy/profil/{index.html, sw.js}
```

**GitHub Pages deployment:**

The `.github/workflows/deploy.yml` workflow runs `build.sh` on push to `main`
and deploys `deploy/profil/` as a GitHub Pages artifact.

To enable: repo Settings → Pages → Source → GitHub Actions.

Live: https://ifinta.github.io/profil/

### Internationalization (i18n)

Every user-facing string is abstracted behind the `UiI18n` trait, with a factory function selecting the correct implementation based on the active `Language`.

**8 supported languages:** English, Hungarian (default), German, French, Finnish, Spanish, Greek, Italian

**Adding a new language** requires two steps:

1. Add a variant to the `Language` enum in `src/i18n.rs`
2. Create a new implementation file in `src/ui/i18n/` and register it in the factory function

## Target Platforms

| Platform | Status | Notes |
|----------|--------|-------|
| Web (WASM/PWA) | ✅ Supported | Primary target — installable via browser |
| iOS Safari (PWA) | ✅ Supported | Share → "Add to Home Screen" |
| Android Chrome (PWA) | ✅ Supported | Menu → "Add to Home screen" |
| Desktop Chrome/Edge (PWA) | ✅ Supported | Address bar install icon |

## Prerequisites

```bash
# Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# Dioxus CLI
cargo install dioxus-cli

# Node.js (>= 18, for bundle_sw.js)
```

## Build & Run

```bash
# Clone the repository
git clone https://github.com/ifinta/profil.git
cd profil

# Development server with hot-reload
dx serve --platform web

# Full release build + bundled offline deployment
./build.sh
# Output:
#   deploy/profil/ — bundled offline deployment (index.html + sw.js only)

# Serve locally:
npx serve deploy/ -l 8080
# → http://localhost:8080/profil/
```

### Feature Flag

| Flag | Description |
|------|-------------|
| `web` | Browser PWA via WASM (default) — Dioxus web, web-sys localStorage, QR code generation |
