# Boo app (shell)

Ships as **Boo** (founder 2026-12-18): one app, add-ons Boo, Build, Team, Front Desk agents, Box. Folder, package and bundle ids still say kairmel (renaming them breaks updates); visuals: [DUET.md](DUET.md).


A thin Tauri 2 shell for Kairmel, Comma, Bocalines, Gloop/Boo and receptionist, and the
local AI box. The desktop **Workspaces** menu switches the same window between
products. Android starts on the bundled workspace launcher and uses system
Back to retrace web navigation. The existing **Kairmel** desktop menu still
opens the creator and merchant destinations.

## Run it in dev

```bash
pnpm install
KAIRMEL_URL=http://localhost:3000 pnpm dev
```

`pnpm dev` runs `tauri dev`, which first runs `pnpm build` (generates the
local offline page into `dist/`) and then launches the shell. Point
`KAIRMEL_URL` at whatever is serving the Kairmel app locally; `http://` is
only accepted on loopback (`localhost` / `127.0.0.1` / `[::1]`, any port) —
see [Security model](#security-model).

## Build an installer

```bash
pnpm install
pnpm tauri build --bundles nsis          # targets https://kairmel.com
KAIRMEL_URL=https://staging.example pnpm tauri build --bundles nsis   # another origin
```

The build-time settings below are read with Rust's
`option_env!` — i.e. at **compile time**. They must be set in the
environment *before* `cargo`/`tauri build` runs; changing them means
rebuilding. The installer lands in
`src-tauri/target/release/bundle/nsis/Kairmel_<version>_x64-setup.exe`.

## Configuration

| Build-time variable | Default | Meaning |
| --- | --- | --- |
| `KAIRMEL_URL` | `https://kairmel.com` | The Kairmel origin. Must be `https://`, or `http://` on loopback only. |
| `KAIRMEL_MARCHE_URL` | `https://marche.kairmel.com` | The Marché origin allowed in-app. Uses the same URL validation as `KAIRMEL_URL`. |
| `COMMA_URL` | Unset | Comma URL. Comma is omitted when unset. |
| `BOCALINES_URL` | Unset | Bocalines call and agent builder URL. Bocalines is omitted when unset. |
| `GLOOP_URL` | `https://growthlooplab.com` | Gloop, Boo and receptionist entry point. |
| `ENGINE_URL` | Unset | YAATAL Engine base URL. Uses the same validation as `KAIRMEL_URL`. |
| `BOX_URL` | `http://127.0.0.1:8000` | Box workspace URL and API origin. |
| `BOX_SIDECAR` | Unset | Absolute path to an installed foreground `yaatal-box` executable on desktop. |
| `KAIRMEL_PATH_CREER` | `/` | Path for the **Créer** menu entry (start a site by voice or chat). |
| `KAIRMEL_PATH_APPS` | `/apps` | Path for the **Mes apps** menu entry. |
| `KAIRMEL_PATH_DECOUVRIR` | `/discover` | Path for the **Découvrir** menu entry. |
| `KAIRMEL_PATH_BOUTIQUE` | `/sales` | Path for **Boutique**. |
| `KAIRMEL_PATH_COMMANDES` | `/sales/orders` | Path for **Commandes**. |
| `KAIRMEL_PATH_ARGENT` | `/sales/money` | Path for **Argent**. |
| `KAIRMEL_PATH_DIRECT` | `/live` | Path for **Direct**. |
| `KAIRMEL_PATH_COMPTE` | `/settings` | Path for **Compte**. |

Each path resolves against `KAIRMEL_URL` and must preserve its scheme, host and
port (`src-tauri/src/config.rs`). **Boo Home** (`src/offline.template.html`, `src/launcher.mjs`) is the first screen on desktop and Android (founder, 2026-12-18). It is bundled, so it also shows with no connection. Tiles: Boo, Build, Team, Front Desk agents, Box, with Toolkits as a link; it offers the add-on used last, and the desktop **Add-ons** menu has **Boo Home** to come back.

**Toolkits** opens from the desktop **Workspaces** menu and from the Android
launcher. Gloop links to `/app` and `/api` on the configured Gloop origin and
lists the Gloop Kit v0.1 skills and `gloop-voice` MCP server.

The Engine card targets `@yaatal-labs/client` 0.3.0-beta.1 (v0.3 beta), which
supports one configured Engine instance. Set `ENGINE_URL` before running the
Tauri build so both Rust and the bundled page use the same URL. The card displays
the installed SDK version and checks reachability with a read-only product
search without a token. Engine must allow anonymous product search and CORS
from the bundled webview origin for this check to succeed. When the URL is
unset, the card displays **Engine not configured**.

The SDK Git dependency uses **`main` as a temporary pin placeholder**. Resolve
it to a verified beta tag or commit and refresh `pnpm-lock.yaml` with
`pnpm install` when GitHub is reachable. Frozen installs require that lockfile
update.

**Local box** opens a bundled status page. It shows the results of the two API
checks, the model catalog and route health reported for yaatal-brain (llama.cpp),
mimo-9b (SGLang), ears and mouth. A model can be listed with unknown health.
The **Open box** link opens the configured box web UI.

| Runtime variable | Default | Meaning |
| --- | --- | --- |
| `BOX_API_KEY` | Unset | Optional bearer token read by Rust from the shell process environment. |

When configured, the desktop sidecar starts at launch using
`--host 127.0.0.1 --port <BOX_URL port>`. Use a foreground executable that
accepts those flags and handles its own backend setup. The shell requires an
`http://127.0.0.1:<port>` box origin for this mode, checks for an existing
listener, watches startup and process exit, and stops its own child on normal
app exit. The runtime key is passed by environment to the configured child.
An existing box can be used with `BOX_SIDECAR` unset.

See [native merchant navigation](NATIVE-MERCHANT-WORKSPACE.md) for path rules and
the hosted deployment dependency. Merchant business logic remains in Kairmel and Engine.

## Android

Install JDK 17 and the Android SDK (including platform tools, build tools and
an SDK platform), plus NDK 27 via Android Studio's SDK Manager. Set these
Android build environment variables before running the CLI:

| Variable | Meaning |
| --- | --- |
| `ANDROID_HOME` | Absolute path to the Android SDK (usually `%LOCALAPPDATA%/Android/Sdk` on Windows). |
| `NDK_HOME` | Absolute path to the installed NDK 27 directory under the SDK's `ndk/` directory. |

Add the Rust targets, then build the checked-in Android project from `apps/kairmel-shell`:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
pnpm tauri android build --apk --target aarch64 --target armv7
```

The generated `src-tauri/gen/android/` project is committed; generated schemas
and build outputs stay ignored. The APK lands in
`src-tauri/gen/android/app/build/outputs/apk/universal/release/`.

**Signing.** A release APK is signed only when `src-tauri/gen/android/keystore.properties`
exists (gitignored, never committed) with `storeFile`, `storePassword`, `keyAlias` and
`keyPassword`; without it Gradle produces an unsigned APK that phones refuse to install.
Tester builds use a test key (`kairmel-test`) kept outside the repo; a Play Store release
needs its own upload key, and testers will have to uninstall the test build first (Android
refuses an update signed by a different key). `--debug` builds need no keystore but bundle
large debug symbols, so don't hand those to testers.

`src-tauri/tauri.android.conf.json` is merged into the base config by Tauri 2.
It sets the Android package name to `com.kairmel.app` and disables desktop
bundle targets; the desktop identifier remains `com.kairmel.desktop`.
Android uses the bundled workspace launcher and skips the desktop sidecar,
native menu, single-instance plugin and window-state plugin. GitHub sign-in stays inside the app.
Google sign-in opens the system browser because Google blocks OAuth in
embedded WebViews (`403 disallowed_useragent`). The session returns through
the native handoff described in [Google sign-in](#google-sign-in).

The workspace origins are compiled into the Android app as well. On a physical
device, loopback refers to the device. Android release WebViews restrict
cleartext web navigation, so use HTTPS for a reachable box web UI. The bundled
status page uses Rust for its API requests. Authenticated status requires the
runtime key to be provisioned in the Android process environment.

## Google sign-in

Google refuses OAuth inside embedded WebViews (`403 disallowed_useragent`), so the shell
runs it in the system browser and hands the session back through a deep link. The full
contract shared with the Kairmel server is in [`NATIVE-GOOGLE-AUTH.md`](NATIVE-GOOGLE-AUTH.md);
the shell side lives in `src-tauri/src/native_auth.rs` (pure, unit-tested) and `lib.rs` (wiring).

1. The page navigates to `<origin>/api/auth/oauth/google[?redirect_url=...]`. The navigation
   handler cancels it, generates a verifier (32 random bytes, base64url, kept in memory only,
   one pending login, 10 min TTL) and opens the system browser at the same URL plus
   `native_challenge=base64url(SHA-256(verifier))`.
2. After Google, the server shows a page that opens `com.kairmel.app://auth/callback?code=<code>`
   (button "Retourner dans l'application" as fallback).
3. The shell receives the deep link, takes (and clears) the verifier, and loads
   `<origin>/api/auth/native/exchange?code=<code>&verifier=<verifier>` in the main WebView; the
   server sets the session cookies there. Unknown links, bad codes and missing or expired
   verifiers are ignored.

Constants: scheme `com.kairmel.app`, host `auth`, path `/callback`, params `native_challenge`,
`code`, `verifier`. **Server dependency:** the Kairmel server must implement the
`native_challenge` start and `/api/auth/native/exchange`; without it the browser step works
but the app never receives a session.

The page gets no Tauri permission for this (`capabilities/main.json` stays empty; the
deep-link JS API is not exposed). Desktop: the single-instance plugin (with its `deep-link`
feature) forwards a second launch's URL to the running app. Android: the deep-link plugin
injects the `com.kairmel.app://auth/callback` intent filter into `AndroidManifest.xml` (the
block marked `DEEP LINK PLUGIN` is generated; keep it).

**Test on desktop:** install the NSIS build (the installer registers the scheme; a bare
`cargo run` does not), open the app, click "Google" on the sign-in screen, finish in the
browser, then click "Retourner dans l'application". The app window regains focus and lands
signed in.

## Security model

1. **Hosted workspaces.** The main webview hosts the selected product and
   retains the empty `main` permission set for hosted pages. The switcher is
   native chrome on desktop and a bundled page on Android.
2. **Bundled-page access.** The local-only capability grants two app commands.
   Rust checks the bundled page URL before returning configured workspace links
   or sanitized status. Neither command accepts a network destination.
3. **Navigation allowlist.** Kairmel, Marché, Gloop and box destinations match
   by scheme, host and port. Comma, Bocalines and Engine are added only when
   configured and use the same origin matching. The Toolkits page also limits
   Engine requests to its configured origin in the page CSP. Bundled assets and the existing
   HTTPS GitHub sign-in endpoints also stay in the window. Other `https`,
   `http`, `mailto`, `tel`, `whatsapp` and `sms` URLs go to the OS handler.
   Other schemes are blocked. Google OAuth uses the system browser.
4. **URL validation.** All configured origins use the same validator. HTTPS is
   accepted, HTTP requires loopback, and credentials in URLs are rejected.
   Invalid settings stop startup.
5. **Box credentials.** Rust sends the runtime bearer token only to
   `BOX_URL` at `/v1/box` and `/v1/models`, with redirects and proxies
   disabled. The webview receives status and known route indicators.
   The optional sidecar binds IPv4 loopback and runs as a desktop child process.

## What's intentionally not here

- **No updater** — TODO before a real release (Tauri's updater plugin, with
  a signing key and an update manifest host).
- **No code signing** — TODO; the NSIS installer is unsigned, so Windows
  SmartScreen will warn on first run. Needed before distributing outside the
  team.
- **Icon** — `src-tauri/icons/` is generated (via `tauri icon`) from
  `src-tauri/icons/source/kairmel.svg`, the Kairmel mark (same file as kairmel.com's
  `favicon.svg`). After changing the mark, re-run
  `pnpm tauri icon src-tauri/icons/source/kairmel.svg` and keep only the files listed here.

## Tests

See [Android build verification](ANDROID-VERIFICATION.md) and the
[installed-client acceptance matrix](../../docs/contracts/kairmel-native-acceptance.md)
for build evidence and remaining device checks.

- `src-tauri/src/kairmel.rs` — Rust unit tests for URL validation
  (`validate_kairmel_url`) and the navigation allowlist decision
  (`is_internal_navigation`, `is_local_asset`, `should_stay_in_webview`),
  including Marché, GitHub OAuth, Google exclusion and the external scheme
  allowlist (`should_open_externally`).
  Run with `cargo test` from `src-tauri/`.
- `test/offline.test.mjs` — Vitest tests for the local offline page's pure
  JS (the reachability probe and retry wiring). `test/workspaces.test.mjs`
  covers launcher destinations, box status labels and Toolkits rendering. Run with `pnpm test`.

## Layout

```
apps/kairmel-shell/
  src/                    workspace launcher, box status and Toolkits assets
  scripts/build-static.mjs   generates dist/ (the offline page) from src/
  test/                   Vitest tests for src/offline.mjs
  src-tauri/
    src/kairmel.rs        URL validation + navigation allowlist (unit tested)
    src/config.rs         reads Kairmel / Marché URLs and workspace paths at build time
    src/menu.rs           desktop creator and merchant menu
    src/lib.rs            window setup, on_navigation handler, plugins
    capabilities/main.json  empty permission set for the "main" window
    tauri.android.conf.json  Android package identifier and bundle overrides
```
