# Gala Client Changelog

## 0.70.26

**Gala Client v0.70.26: Original STS Studio Cosmetics, Free Server · Beacon Hosting, Open-Source Release & Wardrobe Upgrade** (2026-12-09)

### Features
- **Original Gala Client Cosmetics Drop**: Retired all upstream/third-party cosmetics proxying across Java, Bedrock, Web Store, and in-game clients; launched original STS Studio capes, wings, hats, auras, pets, boots, gloves, glasses, animated nameplates, bandanas, and emotes with native 3D LookThumb previews.
- **Free Server · Beacon Hosting Tab**: Launched the Free Server tab powered by Beacon Hosting with cloud queue verification, 5-digit OTP claim flow, custom `.galaclient.com` subdomain/software/version setup, partner promo (`NEXUS20`), and NexGems rewards.
- **Unified Open-Source Release**: Published clean GNU GPL-3.0 repositories at `STS-STUDIO/gala-client` and `STS-STUDIO/gala-client-mod` with updated in-game companion mods (`2.6.2`) and Bedrock Overlay (`Gala-Bedrock-Tools.zip`).

### Fixes
- **Strict Main/Dev Channel Isolation**: Compile-time & runtime isolation ensures Main release builds never invoke Developer gate prompts or Dev channel endpoints, and cleans any leftover Dev artifacts from non-developer devices.
- **Wardrobe & Overlay Stability**: Fixed conditional hook modal panics in Free Server configuration, aligned NexGems pricing (`* 69`) across all store clients, and updated Bedrock Overlay UI and animated preview loading.

## 0.70.25

**Gala Client v0.70.25: All-Version Mod Compatibility, Gala Account Skins In-Game, Pause Preview Fix & Faster Launches** (2026-12-08)

### Fixes
- **All-Version Fabric & Ornithe Mod Compatibility**: Updated `OneConfig` (`1.11.1` / `1.11.0`), `PolyCompose` (`3.1.4` / `3.1.3`), `EvergreenHUD` (`3.10.3`), `fabric-language-kotlin` (`1.14.4+kotlin.2.5.0`), and in-game Gala Client (`2.6.2`) across all 10 supported Java versions (`1.8.9`, `1.21.1`, `1.21.4`, `1.21.5`, `1.21.8`, `1.21.10`, `1.21.11`, `26.1.2`, `26.2`, `26.3`), and prevented override sync from downgrading newer bundle mods.
- **Launcher Skins Synced In-Game (`Gala Account` & Offline)**: Fixed in-game skin resolution so skins equipped in the launcher Wardrobe apply cleanly in-game (Main Menu, Wardrobe, and Pause Menu) for Gala Account and offline players without misidentifying Gala tokens as Microsoft sessions.
- **Pause Menu Character Preview**: Repositioned the in-game Pause Menu player preview and nametag cleanly to the right of the pause buttons so they never overlap, while keeping the full character framed even with hats and cosmetics.
- **macOS Auto-Updater & Error Handling**: Stripped macOS AppleDouble (`._*`) resource-fork entries from macOS update archives so in-app updates install cleanly, and surfaced update download/install failures cleanly instead of stalling progress.
- **Faster Game Launches & Branding**: Added parallel CDN verification caching, skipped redundant pre-launch update checks on fresh clusters, updated Discord detection to `Gala Client`, and removed leftover OneClient/PolyPlus strings across in-game screens.

## 0.70.24

**Gala Client v0.70.24: All-Version macOS Bedrock Wine Fix, Client-Only Windows Enforcement, Per-OS Updaters & Expanded Bedrock Settings** (2026-12-07)

### Fixes
- **macOS Bedrock All-Version Crash Fix (`0x80040154`)**: Automatically imports complete WinRT `ActivatableClassId` (`mcwinrt.dll`, `gala_vault.dll`, `twinapi.appcore.dll`, `windows.ui.dll`, `windows.storage.dll`, `windows.web.dll`) and GameInput COM registry keys alongside `system32` shims so all supported GDK Bedrock versions (`1.21.120+` through `1.26.65.1+`) initialize cleanly even from a brand-new Wine prefix.
- **Reliable Wine Prefix Initialization & Xbox Sign-In**: Serialized Wine prefix creation with `wineserver -w` verification (eliminating `"system32 directory is missing"` errors), fixed `launch-wrapper.sh` so incompatible Xodus MSA refresh tokens no longer corrupt `xgr/auth.json`, and added Wine crash / `winedbg` detection so launch progress never stalls at 90%.
- **Windows Native Bedrock & Gala Client Lock**: Completely removed Wine/DXMT runtime detection and messaging from Windows builds and enforced `Gala.Bedrock.Client.dll` injection verification on Windows (blocking uninjected vanilla fallback).
- **Separated macOS & Windows Updaters**: Split update endpoints into `/latest-macos.json` and `/latest-windows.json` (plus Dev channel equivalents) while keeping `/latest.json` compatibility for existing versions.

### Features
- **Bedrock Settings Overhaul**: Expanded Bedrock instance settings to match Java Settings parity — including Instance Details & Folder Mode, `.zip` Instance Export, Auto-Update Tools toggle, Content Migration, Desktop Shortcut creation, Fullscreen/FPS/Render Distance/VSync/`options.txt` controls, Graphics Backend selector, Custom Resolution/Env/Launch Args, Wine/Client Repair, Shader Cache Cleanup, and Reset Settings.

## 0.70.23

**Gala Client v0.70.23: All-Version Bedrock Wine Overhaul, Gala Jar Manifest Sync & Gala Health Banner** (2026-12-07)

### Fixes
- Gala Services Health Banner: Switched launcher status monitoring from Polyfrost to `galaclient.com/api/health` and updated banner branding to **"Gala services are experiencing issues."**
- Verified In-Game Client Jar Sync: Client resource resolution now checks both file size and SHA-256 against `client-manifest.json` so `gala-client-*.jar` updates always apply (fixing stale EOS/OIDC startup errors on 26.2+).
- All-Version Bedrock & Wine Support: Replaced fixed 600s large-file timeouts with streaming (`xodus-cli streaming`) and resumable `.part` downloads, ensured automatic Wine prefix initialization even when reusing an existing Wine engine, fixed `GALA_REAL_HOME` Xbox MSA token lookup inside `launch-wrapper.sh`, prevented partial `.msixvc` files from appearing as Installed, and added clear messaging that UWP builds older than `1.21.120` require Windows while Wine supports GDK `1.21.120+`.

## 0.70.22

**Gala Client v0.70.22: Shared Launcher/In-Game Accounts, Premium Skin Previews & Automatic Dev Cleanup** (2026-12-07)

### Features
- Live Shared Accounts: Minecraft and Gala accounts added, switched, or removed in the in-game client now sync automatically with the open Gala Client Launcher (and vice versa) while keeping Main and Dev profiles strictly isolated.

### Fixes
- Premium (Microsoft) Skin Previews: Fixed Microsoft accounts reverting to default Steve/Noor skins inside the in-game Pause Menu and Wardrobe 3D preview while keeping animated emotes untouched.
- Safe Cleanup of Unauthorized Dev Builds: Release Main builds now automatically remove leftover Gala Client (Dev) installations and caches on verified non-developer devices while leaving Main data and verified developer machines completely untouched.

## 0.70.21

**Gala Client v0.70.21: Gala Account Skins, Website Auto-Sync & Windows Uninstaller** (2026-12-06)

### Features
- Gala Account Skins & In-Game Sync: Players using a Gala Account can now add, upload, wear, and sync skins both in the launcher Wardrobe and in-game without being asked for a Microsoft account.

### Fixes
- Windows Uninstaller Registration: Windows installers now write `Uninstall.exe` and proper `UninstallString` entries under Installed Apps while keeping Main and Dev directories and registry entries completely isolated.
- Live Website Version Badge & Links: `galaclient.com` now syncs download links and version labels from `/latest.json` with `no-cache` headers so users always see and download the latest build.

## 0.70.20

**Gala Client v0.70.20: Gala Account Onboarding Card, Sign-In Polish & Channel Isolation** (2026-12-06)

### Features
- Gala Account Onboarding Card: The signed-in Onboarding screen now displays your Gala profile avatar, username, email, and real NexGems icon and live balance.
- Live NexGems & Checkout Sync: Automatically refreshes your NexGems balance on startup and checkout events with hardened Bearer token authentication.

### Fixes
- Safari Sign-In Popup Fix: Prevented `"Safari cannot open the page because the address is invalid"` errors on desktop macOS after browser Gala Account login.
- Clean Branding & Sign-In Tab: Removed leftover `Gala Client (One)` text from the Terms of Service and added the Gala Client icon to the local authentication callback tab.
- Complete Channel & Updater Isolation: Kept Main storage, Windows shortcuts, protocol handlers, and updater manifests cleanly separated from Dev builds, while preserving compatibility across earlier releases.

## 0.70.19

**Gala Client v0.70.19: Auto-Update Fix & Complete Changelog History** (2026-12-06)

### Fixes
- Auto-Update Install Loop: Fixed updates downloading to 100% and then installing nothing, so the same update was offered again on every launch (macOS, Windows, and Dev). The updater's embedded verification key had one mistyped character in its key id, so every release signature was rejected right after the download. Gala Client now accepts the correct key and still accepts the old id, so existing installs can update in place.
- Full Changelog History: The in-app Changelog now lists every release from 0.70.13 onward, including 0.70.14 through 0.70.19, instead of stopping at 0.70.13.

## 0.70.18

**Gala Client v0.70.18: Live In-Game Emotes, Wardrobe Skin Previews, Bedrock Skins & Windows Fixes** (2026-12-06)

### Features
- Animated In-Game Emote Previews: Marketplace, Wardrobe, Emote Wheel, and Lobby previews now render animated emotes on your player skin in-game.
- Live Player Skins Across Wardrobe: Wardrobe store cards, owned cosmetic cards, emote cards, and 3D previews render your active Java or Bedrock skin instead of a default Steve texture.
- Bedrock Skin Grabbing & Applying: Bedrock mode reads your local `minecraftpe/custom.png`, isolates Java/Bedrock Wardrobe caches, and lets you upload/equip Bedrock skins directly from the launcher.

### Fixes
- Pride Cape & Backpack Visibility: Fixed in-game capes (such as Pride Cape) being hidden while backpacks or swords like Basic Sword are equipped, and kept Gala capes above WaveyCapes.
- Offline & Cracked Wardrobe Reliability: Eliminated leftover `"Minecraft didn't accept the sign-in"` errors, `Gala+` branding leftovers, and blank `Gala+ capes` headers.
- Microsoft OAuth Error Reporting: Browser post-redirect failures now surface immediately instead of timing out after 15 minutes.
- Windows Icon & Auto-Update Shortcuts: Embedded application icon resources into the Windows executable and NSIS shortcuts, updated install paths/taskbar shortcuts, and ensured updated in-game runtime jars download automatically when `client-manifest.json` updates.

## 0.70.17

**Gala Client v0.70.17: Microsoft OAuth Fix, Wardrobe Skins & Emotes, NexGems History & macOS Header** (2026-12-06)

### Features
- NexGems Purchase History: Wired Purchase History directly to your Gala Account showing both NexGems Purchased (PayNow) and NexGems Spent (cosmetics & emotes) with item names, dates, and totals.
- Live Player Skins on Emotes & Previews: Wardrobe emote cards and 3D previews now resolve your player skin by username even when playing offline or with a Gala Account.

### Fixes
- Microsoft Sign-In Fix: Routed Microsoft OAuth cleanly through Gala Client's registered callback so sign-in succeeds without `redirect_uri` errors.
- Wardrobe Outfits, Skins & History Access: Removed remaining Microsoft account gates so cracked/offline and Gala Account players can use all Wardrobe tabs freely.
- Fixed Double-Model Emote Card Overlap: Fixed transparent animated WebP overlays stacking over static covers in Wardrobe cards.
- macOS Header Alignment: Adjusted left padding so the G logo and GALA CLIENT title sit cleanly in the top-left corner.

## 0.70.16

**Gala Client v0.70.16: Gala Microsoft Auth, Full Cracked Support & Unified Updater** (2026-12-05)

### Features
- Official Gala Microsoft Sign-In: Switched Microsoft OAuth app registration to Gala Client's Azure App ID for native Gala branding during sign-in.
- Full Independent Offline / Cracked Support: Offline and cracked accounts can now be added, set as active, and launched directly without requiring any Microsoft account.
- Channel Isolation & Branding: Renamed main launcher display from "Gala Client (One)" to "Gala Client" and isolated dev-channel storage to `One-dev` so test instances and settings stay separate from Main.

### Fixes
- Unified Auto-Updater & Signing Key: Pointed Main updates to `https://galaclient.com/latest.json` with Gala's official signing key so future updates download and verify cleanly.
- Removed "Microsoft Account required" warnings from the profile dropdown, Accounts page, and launch validation when playing offline or with a Gala Account.

## 0.70.15

**Gala Client v0.70.15: Bedrock Injection Reliability, Universal Wardrobe & Startup Settings** (2026-12-04)

### Features
- Bedrock ClickGUI Keybind: Defaulted Bedrock ClickGUI keybind to `RightShift` across fresh and existing installations.
- Open on Startup Setting: Added an **Open on Startup** toggle in Launcher Settings.
- Universal Wardrobe Access: Enabled Wardrobe cosmetics, outfits, skins, saved outfits, cart, and history for all players regardless of account type.

### Fixes
- Bedrock Injection & Progress: Added progressive injection status (`35%` -> `55%` -> `75%` -> `90%`), DX11 swapchain check, 3x retry loop, and `logs/injector.log` diagnostics.
- Wardrobe Try-On Previews: Fixed bundled items (such as Basic Sword and Pride Cape) not rendering in preview by falling back to the first bundled variant piece.
- Gala Account & Offline Fallback: Allowed Gala Account virtual sessions to launch and updated Collaborators placeholder to "Gala username".

## 0.70.14

**Gala Client v0.70.14: Bedrock In-Game Storefront, Cross-Player Sync & Windowing** (2026-12-04)

### Features
- Bedrock In-Game Overlay & Storefront: Added auto-authenticated Gala Account session inside Minecraft Bedrock with live Gala Username, NexGems balance, interactive `[F8]` Storefront & Wardrobe, and online Gala players.
- Cross-Player Cosmetics Sync: Live WebSocket sync for Java cosmetics, colors, and emotes across Gala Client players plus Bedrock online player cosmetic sync.
- Expanded NexGems Bundles: Added 100 NexGems and 300 NexGems options in Purchase NexGems wired to PayNow checkout.

### Fixes
- Friends & Gala Usernames: Add Friend now resolves Gala usernames directly and friends, chats, and parties show Gala Usernames cleanly.
- macOS Native Windowing: Restored native macOS traffic lights and centered default launch window sizing.

## 0.70.13

**Gala Client v0.70.13: Public Bedrock Client Release for Windows & macOS & Full Rebrand** (2026-12-02)

### Features
- Public Bedrock Client Support (Windows & macOS): Automatically provisions and injects the Gala Bedrock Client on both Windows (UWP and GDK) and macOS with zero manual setup.
- Full Gala Client Bedrock Branding: Replaced remaining third-party watermarks, inventory badges, client logos, and UI text inside Bedrock Client with the official Gala Client logo and branding.

### Fixes
- Windows Bedrock Integration: Added automatic theme synchronization, Windows com.mojang pack/world detection, and GDK launch support.

## 0.70.12

**Gala Client v0.70.12: Gala Account Social & Marketplace Sync, Pet/Emote 3D Previews & Stability** (2026-12-02)

### Features
- Gala Account Social & Profiles: In-game Friends, Friend Requests, Blocked list, Messages, and Friend Profiles are now wired directly to your Gala Account instead of Minecraft usernames, refreshing automatically when you sign in, switch accounts, or sign out.
- Gala Account Marketplace & Equipped Sync: Cosmetic ownership, NexGems balance, purchases, and worn cosmetics (wings, hats, capes, pets) are bound to your Gala Account and sync live on login and logout.
- Bedrock Logs & Version Parity: Unified live auto-scrolling Bedrock console logs with the Java logs experience and consolidated recent multi-version runtime stability fixes across 1.8.9 through 26.3.

### Fixes
- Pet & Emote Previews + In-Game Playback: Fixed invisible Pet previews, missing static card thumbnails in Wardrobe and Marketplace, Emote preview animations, and local in-game Emote playback.

## 0.70.11

**Gala Client v0.70.11: Bedrock Logs Parity, Core Mod Stability & Multi-Version Fixes** (2026-12-01)

### Features
- Bedrock Live Logs Parity: Matched Bedrock console log streaming, filtering, and share controls to the Java Logs view.
- Account & Cosmetics Store Sync: Improved Gala Account session validation and store catalog loading inside the client.

### Fixes
- Resolved crash issues across 1.21.4 through 26.3 including OneConfig library packaging, shader compatibility, and client startup stability.

## 0.70.10

**Gala Client v0.70.10: Wardrobe Refinements & Client Runtime Updates** (2026-11-30)

### Features
- Wardrobe & Marketplace Performance: Faster catalog caching, cleaner outfit preview framing, and smoother tab transitions.

### Fixes
- Resolved skin refresh edge cases, multiplayer server sorting details, and macOS/Windows auto-updater packaging checks.

## 0.70.9

**Gala Client v0.70.9: Bedrock Visual Parity, Replay Integration & Direct Discord Routing** (2026-11-28)

### Features
- Bedrock Replay Browser & Finder Actions: View, reveal in Finder, and delete Bedrock .flrreplay recordings directly inside the launcher Replays tab.
- In-Game Bedrock Purpled Theme & Gala Badging: Replaced legacy branding across ClickGUI, Cosmetics menu, Replay modal, and splash banner with official Gala purple theme and white G glyphs.
- Clean In-Game Xbox Authentication: Removed duplicate Sign in with Xbox launcher button; Xbox accounts now authenticate natively in-game with zero launcher interference.

### Fixes
- Direct Discord Link & Welcome Banner: Configured galaclient.com/discord to redirect straight to discord.gg/stsstudio and updated in-game donation links to Gala Client.
- Bedrock World Import & Storage Stability: Resolved world import picker failure by integrating direct Bedrock world imports.

## 0.70.8

**Gala Client v0.70.8: Interactive 3D Cosmetic Preview, NexGems Store & Purchase History** (2026-11-28)

### Features
- Interactive 3D Cosmetic Preview: Preview wings, hats, swords, particle auras, and animated capes directly on your own Minecraft skin with 360-degree rotation and smooth zoom.
- Real-Time Cosmetic Animations: Wings, ears, and particle auras now animate in real time inside the Wardrobe preview.
- Gala Cape & Store Overhaul: Added the free Gala Cape, streamlined Wardrobe tabs (Cosmetics, Outfits, Skins, Emotes), and added category jump anchors.
- NexGems Store & PayNow Top-Up: View your live NexGems balance in the Wardrobe header, purchase NexGems packs securely via PayNow, and track all paid and free claims in Purchase History.
- Gala Account Security: NexGems balances and cosmetic purchases are strictly linked to your authenticated Gala Account, with automatic sign-in prompts at cart and checkout.
- Store Performance & Branding: Switched store cards to fast lazy-loaded thumbnails and updated the macOS/Windows system tray icon with the Gray G logo.

### Fixes
- Resolved in-game Wardrobe skin display on servers, animated cape loading, Wardrobe breadcrumb title, and multiplayer sort tooltip text.

## 0.70.7

**Gala Client v0.70.7: Bedrock Wine & Metal 3 Pipeline Optimization** (2026-11-27)

### Features
- Apple Silicon Metal 3 Acceleration: Upgraded MoltenVK layer and MoltenVK pipeline cache for Apple M-series chips for stable 60+ FPS on macOS.
- XGameRuntime & Identity Bridging: Streamlined in-game Xbox Live auth token caching and persistent session state.

### Fixes
- Bedrock Shader Memory Management: Mitigated vertex attribute allocation stalls during high-chunk server traversal.

## 0.70.6

**Gala Client v0.70.6: Cross-Platform Performance Mods & Sodium Synchronization** (2026-11-27)

### Features
- Sodium & Iris Auto-Provisioning: Added automatic performance mod injection for high-FPS competitive gameplay on supported versions.
- RAM Disk Cache Engine: Accelerated temporary asset staging for seamless cross-session startup.

### Fixes
- Fixed intermittent game window focus loss during native dialog display on macOS.

## 0.70.5

**Gala Client v0.70.5: In-Game Wardrobe Network & Asset Seeder Overhaul** (2026-11-26)

### Features
- Dynamic Asset Seeding: Replaced PE-level resource extraction with high-resolution Gala Client vector and glyph textures.
- Reduced memory consumption of background replay packet buffering by 35%.

### Fixes
- Addressed cosmetic metadata synchronization across multi-region server connections.

## 0.70.4

**Gala Client v0.70.4: Unified Instance Management & Offline Fallback** (2026-11-26)

### Features
- Offline Instance Verification: Cached instance configuration checksums locally for offline and low-latency startup.
- 3-Column Shell Stability: Polished sidebar account switcher, persistent profile badge, and window controls overlay.

### Fixes
- Eliminated intermittent IPC timeout during background instance launch synchronization.

## 0.70.3

**Gala Client v0.70.3: Gala Client Creation Option, Cross-Version Launch Fixes & Windows Remote Jar Sync** (2026-11-25)

### Features
- Direct Gala Client Setup Option: Added a recommended Gala Client option directly on the first Create Instance screen alongside Custom setup.
- Full Gala Client v2.3.0 Runtime for 1.21.1 - 1.21.8: Upgraded legacy 1.21.x client builds to the full PolyPlus/GalaConfig v2.3.0 client runtime.

### Fixes
- Minecraft 26.3, 26.2, 26.1.x, 1.21.11 & 1.21.4 Launch Crashes: Fixed OneConfig bytecode verification and missing WebP/Compose runtime dependencies across all supported versions.
- Windows & Offline Fallback Sync: Launcher automatically fetches updated Gala Client and OneConfig companion JARs when missing or mismatched locally.

## 0.70.1

**Gala Client v0.70.1: Windows Shortcut Fix, Non-Removable Core Client Mods & Crash-Free OneConfig Runtime** (2026-11-24)

### Features
- Protected Core Mods: Gala Client system mods (nexus-client, OneConfig, fabric-api) are locked as permanent built-in client mods in Gala instances so they cannot be accidentally removed or toggled off.

### Fixes
- Windows Desktop Shortcut & Update Stability: Fixed desktop shortcut target resolution across all user accounts, preventing Missing Shortcut dialogs and infinite update loops on Windows.
- Crash-Free Sound Pack Loading: Eliminated PackMetadataResources class loading error in OneConfig across Minecraft 26.1, 26.2, 26.3, and 1.21.11.
- In-Game Gala Backend Connection: Authenticated in-game account session and live WebSocket connection under official Gala Client branding.

## 0.70.0

**Gala Client v0.70.0: Native Windows Bedrock Launch, Smart Crash Diagnosis & Memory Quick-Fix, Stable & Beta Channel Selectors, and Live Install Tasks Tracking** (2026-11-23)

### Features
- Smart Crash Diagnosis & RAM Quick-Fix: Gala Client automatically diagnoses unexpected game exits, detects OutOfMemory (heap exhaustion) during heavy modding or high render distance, and displays an actionable quick-fix button to increase RAM to 4 GB or 6 GB in one click.
- Instance Creation Stable & Beta Channels: Select between Stable and Beta release channels with bidirectional name-to-version and version-to-name synchronization.
- Native Windows Bedrock Execution: Launches Minecraft Bedrock edition natively on Windows via URI protocol and package shell without requiring Wine or third-party wrappers.
- Top Bar Download Tasks Tracking: Instances in installing status are dynamically monitored and displayed in the top bar Download Manager and task drawer.

### Fixes
- Resolved continuous heap backpressure and lighting engine crash during background chunk pregeneration by alerting players when memory limit is exceeded.

## 0.7.0

**Gala Client v0.7.0: Native Windows Bedrock Launch, Smart Crash Diagnosis & Memory Quick-Fix, Stable & Beta Channel Selectors, and Live Install Tasks Tracking** (2026-11-23)

### Features
- Smart Crash Diagnosis & RAM Quick-Fix: Gala Client automatically diagnoses unexpected game exits, detects OutOfMemory (heap exhaustion) during heavy modding or high render distance, and displays an actionable quick-fix button to increase RAM to 4 GB or 6 GB in one click.
- Instance Creation Stable & Beta Channels: Select between Stable and Beta release channels with bidirectional name-to-version and version-to-name synchronization.
- Native Windows Bedrock Execution: Launches Minecraft Bedrock edition natively on Windows via URI protocol and package shell without requiring Wine or third-party wrappers.
- Top Bar Download Tasks Tracking: Instances in installing status are dynamically monitored and displayed in the top bar Download Manager and task drawer.

### Fixes
- Resolved continuous heap backpressure and lighting engine crash during background chunk pregeneration by alerting players when memory limit is exceeded.

## 0.69.0

**Gala Client v0.69.0: In-Game Store NexGems Architecture, PayNow Top-Up Integration, and Direct Asset Streaming** (2026-11-22)

### Features
- NexGems Exclusive In-Game Cosmetics: Cosmetics are purchased strictly using in-game NexGems balance, while PayNow is dedicated exclusively for purchasing NexGems currency packages.
- In-Game PayNow Checkout Modal: Opens PayNow checkout directly in-client for NexGems currency bundles with automatic account balance crediting.
- Direct Binary Asset Streaming: Upgraded cosmetics asset routes to stream raw texture bytes directly with immutable caching headers, eliminating redirect failures in Ktor client.

### Fixes
- Updated official STS Studio Discord community links to discord.gg/stsstudio across client configurations and constants.

## 0.6.8

**Gala Client v0.6.8: Unified Bedrock Creation Flow, 3D Voxel Icon Parity, Group Icon Fix & Download Manager Integration** (2026-11-20)

### Features
- Unified Bedrock Instance Creation: Create Bedrock instances using the exact same creation modal as Java with the 3D Voxel Icon Editor (Upload, Randomize, Customize with 3D blocks), Bedrock game version selector, and modpack/addon import (.mcaddon, .mcpack, .mrpack, .zip) with Java mod loaders cleanly hidden.
- Bedrock Top Bar Download Manager Integration: Bedrock engine version downloads, installs, and game launches now report live progress, percent, and status directly in the top title bar download manager pill.
- SideStore iOS Build Number Sync: Synchronized AltStore source manifest and iOS bundle version to version 2.6.2 build 262 for seamless SideStore updates.

### Fixes
- 3D Voxel Icon Synchronization: Custom 3D voxel icons now display correctly across Bedrock instance page header cards, the left navigation rail sidebar, and Jump In cards instead of falling back to the purple G logo.
- New Group Modal Icon Fix: Corrected instance avatars in the Bedrock New Group dialog to show actual custom 3D voxel icons instead of a static placeholder.
- Cracked Account Skin Notification Loop Fix: Resolved recurring warning toasts for offline and cracked profiles during skin sync and set Steve as the default skin for cracked players.

## 0.6.7

**Gala Client v0.6.7: Bedrock Direct Microsoft Sign-In, Version Isolation & Unified Profiles** (2026-11-20)

### Features
- Direct Microsoft Account Sign-In for Bedrock: Sign in directly using email, password, passkey, or Microsoft Authenticator in Gala Client. Automatically pre-authenticates Wine without any complicated device link code prompts.
- Clean Bedrock Profile UI: Replaced confusing cracked mode labeling on Bedrock with official player Gamertags and Microsoft account profiles. All players can download and play Bedrock without owning Bedrock on Windows.
- Automatic Account Session Synchronization: Default launcher Microsoft accounts automatically sync to Bedrock Wine prefix with zero manual steps.

### Fixes
- Bedrock Version Isolation Fix: Fixed version mismatch where 1.26.65.1 fell back to launching 1.26.63. Extracted 1.26.65.1 package cleanly with dedicated xodus-cli MSIXVC decryption and enforced exact version isolation.

## 0.6.6

**Gala Client v0.6.6: Standalone Wine Engine, Sidebar Edition Parity, Icon Editor & Half-Screen Mode** (2026-11-20)

### Features
- Standalone Built-in Wine Engine: Players without Flarial can now play Bedrock instantly. Gala Client automatically downloads and sets up its own dedicated 64-bit Wine engine with Apple Metal DXMT acceleration.
- Sidebar Rail Edition Parity: When viewing Java Edition, the left sidebar displays Java instances. When viewing Bedrock Edition, the left sidebar switches to show Bedrock instances with instant launch and status indicators.
- Bedrock 3D Voxel Icon Editor: Full icon creation flow with 18 3D voxel symbols, custom background color swatches, randomizer, and image upload support for Bedrock instances.
- Half-Screen Windowed Mode on macOS: All Bedrock versions (old to new) now launch in clean half-screen windowed mode on macOS, while Windows remains full-screen.

### Fixes
- Bedrock Profile & Dressing Room Fix: Resolved the infinite loading spinners in the Dressing Room screen by cleaning stalling PlayFab catalog caches and enabling classic offline custom skins.
- Offline Skin Change Warning Suppressed: Fixed warning toasts for unpurchased and offline cracked profiles.

## 0.6.5

**Gala Client v0.6.5: Bedrock 26.3 Wine Engine, Flarial Discovery & macOS Sequoia Gatekeeper Fix** (2026-11-19)

### Features
- Bedrock 26.3 & 1.26.63 Wine Engine: Integrated full 64-bit Windows Bedrock runner via Wine with DXMT Metal acceleration on macOS and DXVK on Linux, enabling instant play for version 26.3 and modern releases.
- Flarial Wine Auto-Discovery: Gala Client now automatically detects and hooks into your existing Flarial Wine engine, prefix, and downloaded game releases at ~/Library/Application Support/Flarial/macOS/.
- Linux Wine Bedrock Support: Added native Wine Bedrock launch path for Linux distributions with automatic wine64 discovery and Vulkan rendering.

### Fixes
- macOS Sequoia Gatekeeper Fix: Resolved the Damaged and cannot be opened dialog on Apple Silicon Mac Mini M4, M3, and M2 machines by enforcing valid disk code signatures and bundling the Open If Damaged helper script.

## 0.6.4

**Gala Client v0.6.4: Bedrock Page Java Parity, Native Metal Engine & Unified iOS App** (2026-11-19)

### Features
- Bedrock Edition Java Parity: Redesigned the Bedrock Edition page to match Java Edition exactly with a collapsible Jump in section, official BreezeMC Bedrock card, and custom instance cards with 3D isometric cubes.
- Library & Instance Creator: Removed the 181-version download clutter. You can now search, organize groups, and create custom Bedrock instances using the clean + New instance modal.
- Unified Gala Client for iOS: Consolidated mobile downloads into a single official Gala Client app with full Pojav Java engine and server quick-join.

### Fixes
- Native Apple Silicon Bedrock Launch: Fixed extraction error on macOS by integrating the native Apple Silicon Metal engine with direct MoltenVK pipeline for high-performance Bedrock gameplay.

## 0.6.3

**Gala Client v0.6.3: Official Brand Icons, Bedrock Tasks Integration, STS Studio Staff Tools & Locked Closed Tickets** (2026-11-19)

### Features
- Official Gala Brand Icons: Replaced placeholder app icons across macOS Dock, Windows taskbar, and installers with crisp official Gala purple branding.
- Bedrock Edition Tasks Manager Integration: All Bedrock downloads now route cleanly through the top-right Tasks manager dropdown with 3D version artwork cards instead of an inline progress bar on the Home page.
- STS Studio Staff Tools Command Center: Complete parity with STS Studio staff panels featuring top tab rows (Tickets, Issues, Punishments, Requests, Player Lookup, DMs, Sentiment, Revenue, DupeDaddy, Game Logs, Team, Staff Stats, Coverage, Audit Log, Health, Coupons, Snippets, RVI Items, Ads), Owner Preview rank simulator, global search, and 3-column ticket resolution workspace.
- Simplified iOS Companion Installation: 1-tap download for Gala Client iOS with SideStore, AltStore, and Sideloadly guides, and fixed OAuth login redirection loop in Safari.

### Fixes
- Bedrock Auto-Extract on Play: Fixed unextracted version error when clicking Play on a newly downloaded Bedrock version; Gala Client now automatically extracts and launches seamlessly.
- Enforced Closed Support Tickets: Solved and closed support tickets are now permanently locked in the launcher overlay and backend API. Players cannot send messages to closed tickets; a clean resolved banner is displayed.

## 0.6.2

**Gala Client v0.6.2: Instant In-App Update Engine, Interactive DM Play Invites & Beacon Cloud Overlays** (2026-11-18)

### Features
- Instant In-App Updates: Clicking Check for updates now immediately starts downloading the update with live progress in the top-right Tasks dropdown, top bar, and Settings with a 1-click Restart & Install button.
- Interactive DM Play Invites: Invite friends to BreezeMC or Beacon Cloud servers directly from Direct Messages with 1-click join cards.
- Hosting Hub Glass Overlay Modals: Manage 24/7 free Beacon Cloud servers with queue code activation and auto-start public tunnel daemons with zero port forwarding.
- Vanilla JAR Fallback: Added automatic fallback to official Mojang Vanilla JARs for bleeding-edge Minecraft versions.

## 0.6.1

**Gala Client v0.6.1: UUID Support Details Fix, Wine Runtime Optimizations & Staff OTP Sync** (2026-11-18)

### Features
- Bedrock Wine Engine Detection: Enhanced automatic Wine Staging extraction and executable discovery on macOS Apple Silicon.
- Staff Authentication & Fast Login: Staff OTP verification and SSO handoff with instant session caching.

### Fixes
- UUID Support Details Deserialization: Fixed install_job_support_details error when handling custom job IDs with non-UUID prefixes.

## 0.6.0

**Gala Client v0.6.0: Next-Gen Engine, Bedrock Edition (1.26.x + macOS Wine), Friends & Support Overlay, Public Tunnel Hosting & 1-Click FPS Pack** (2026-11-18)

### Features
- Next-Gen Gala Client Engine & Zero-Loss Migration: Rebuilt on a high-speed Rust launcher engine with full Mod, Modpack, Resource Pack, Shader, and Server discovery, interactive 3D Skin Selector, 14-launcher importer, and automatic one-time migration of all existing Gala instances, worlds, mods, settings, and accounts.
- Unified Java & Bedrock Edition on Home (Up to 1.26.65.1): Switch between Java Edition and Bedrock Edition directly on Home. Supports all official Windows Bedrock GDK (1.21.120 to 1.26.65.1+) and UWP releases with Microsoft ownership verification and a built-in auto-managed macOS Wine Staging engine (no CrossOver or external apps needed).
- Friends Chat & Per-Account Support Overlay: Open Friends Chat, Requests, and Support Tickets in a sleek overlay modal from any page. Strict per-account isolation ensures every Gala Account has its own private chats, friends, and email-linked support tickets with zero manual ticket codes.
- Hosting Hub with Live Public Tunnel Daemon: Manage 24/7 free Beacon Cloud servers (queue code activation) or host local Paper, Purpur, and Vanilla servers with custom subdomains (.stealthesleep.com / .beaconhosting.org), live Console with quick commands, server.properties editor, Gala Friends invites, and built-in TCP public tunnel routing with zero port forwarding.
- 1-Click Gala FPS Optimization Pack & Auto Fabric API: Install compatible Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast, Dynamic FPS, ModernFix, and Fabric API in one click on any modded instance. Gala Client also automatically resolves and caches the exact matching Fabric API for every Fabric version (including 26.2 and 26.3).
- Media (Screenshots, Replays & Clips) & 6 Curated Themes: Browse screenshots, inline video highlights, and Replay Mod (.mcpr) files in one place, personalize your launcher and in-game Gala HUD with 6 GPU-optimised themes, and jump straight onto BreezeMC (default Fabric 26.2) from Home.
- Platform-Smart Launch Windows, Crash Reporting & Native Auth: Launches cleanly windowed (1280x720) on macOS and fullscreen on Windows by default, supports Microsoft & Cracked Minecraft accounts, wires automatic and manual crash reports, and removes all third-party ad webviews.

## 0.6.0-dev.11

**Fixed 1-Click FPS Optimization Pack Installer** (2026-11-18)

### Fixes
- Fixed Install FPS Pack Cancelling Immediately: Corrected the native Tauri DownloadReason parameter (

## 0.6.0-dev.10

**Friends & Support Overlay, Per-Account Isolation, Unified Java/Bedrock Home, Built-in macOS Wine Engine & Window Defaults** (2026-11-18)

### Features
- Friends & Support Overlay Modal: Friends Chat, Requests, and Support Tickets now open in a clean overlay modal (just like Settings) with strict per-account isolation, quick BreezeMC invites, profile links, and zero manual ticket codes (tickets load automatically for your signed-in Gala Account email).
- Unified Play Home (Java | Bedrock) & Built-in macOS Wine Engine: Switch between Java Edition and Bedrock Edition directly on Home. On macOS, Gala Client now auto-downloads and configures its own built-in Wine Staging engine automatically (no CrossOver or extra apps required) with all official Windows Bedrock release versions available.
- Platform-Aware Default Launch Window: Minecraft now launches cleanly windowed (1280x720) by default on macOS and fullscreen by default on Windows.

### Fixes
- BreezeMC Branding & Jump in Alignment: Renamed BreezeMC Network to BreezeMC everywhere and matched the Jump in Play button + 3-dot overflow menu pixel-for-pixel with all other instance rows.

## 0.6.0-dev.9

**Native Gala Account Profile & Social Settings** (2026-11-18)

### Features
- Privacy Settings Branding: Updated Telemetry and Discord Rich Presence descriptions in Settings -> Privacy to Gala Client.

### Fixes
- Settings -> Profile & Social Sign-In Fix: Wired Settings Profile and Social tabs directly to your active Gala Account instead of legacy Modrinth auth, showing your real @username, avatar, connected Discord/Microsoft/Google accounts, linked Minecraft profiles, friend requests, and social privacy toggles without asking you to sign in again.

## 0.6.0-dev.8

**Automatic Fabric API Dependency Resolution & Mod Compatibility Guard** (2026-11-18)

### Features
- 1-Click FPS Pack on Fabric: Automatically includes Fabric API if missing when installing the Gala FPS Optimization Pack.

### Fixes
- Fixed Missing Fabric API Crash: Gala Client now automatically downloads, caches, and installs the exact compatible Fabric API version for every Fabric instance (including 26.2, 26.3, and 1.21.x) before syncing the Gala Client in-game mod.
- Zero Duplicate or Stale Mods: Automatically skips installing a second Fabric API if one is already installed, cleans up stale JARs when switching Minecraft versions or loaders, and validates Fabric Loader compatibility before injecting the in-game mod.

## 0.6.0-dev.7

**Bedrock Edition (macOS Wine + Windows), Friends DM Chat & Support Tickets, Replays & Clips, Public Tunnel Daemon & 1-Click FPS Pack** (2026-11-18)

### Features
- Bedrock Edition Support (macOS via Wine + Windows Native): Added a dedicated Bedrock Edition tab with Microsoft for Windows ownership verification, 60+ downloadable Windows Bedrock versions, Wine/CrossOver/Whisky auto-detection on macOS, and native UWP/GDK launch on Windows.
- In-App Friends DM Chat & Support Tickets: Click any friend in the sidebar or open Friends Chat & Support to message friends directly, submit Gala Support tickets, and reply to active tickets inside the launcher.
- Replays & Clips Gallery: Upgraded Media with Screenshots, Video Clips (with inline player & filters), Replay Mod (.mcpr) scanner across all instances, and Auto-Clipper preferences.
- Built-In Public Tunnel Auto-Connect Daemon: Local Hosting servers with a custom subdomain now auto-connect to Gala
- One-Click FPS Optimization Pack: Added a 1-Click Gala FPS Optimization Pack strip to modded instances to auto-install compatible Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast, Dynamic FPS, and ModernFix mods.

## 0.6.0-dev.6

**Automatic Crash Reporting, Upgraded Local Hosting & BreezeMC 26.2** (2026-11-18)

### Features
- Automatic & Manual Crash Reports: Gala Client now automatically uploads crash logs to Gala support when Minecraft exits unexpectedly, plus adds a one-click Send Crash Report button on every instance Logs page.
- Upgraded Local Hosting Control Panel: Choose Paper, Purpur, or Vanilla software, pick a custom subdomain (.stealthesleep.com or .beaconhosting.org) with live availability check, edit server.properties directly in Settings, run Quick Console Commands, and copy invites for your Gala Friends.
- BreezeMC Default Version 26.2: BreezeMC Network in Jump in, Discover Servers, and its dedicated server page now defaults to Fabric 26.2.

## 0.6.0-dev.2

**Fullscreen Controls, BreezeMC Integration, Hosting Hub, Changelogs & Optimised Themes** (2026-11-18)

### Features
- BreezeMC Featured Everywhere: Pinned BreezeMC Network (play.breezemc.fun) at the top of Jump in on Home and Discover Servers for instant one-click Play or pack creation.
- Gala Hosting Hub: Added a dedicated Hosting page featuring Beacon Cloud Hosting (with live 5-minute queue & verification code flow) and Local Hosting for your PC servers.
- Expanded Launcher Import: Added auto-detection and importing for Prism, MultiMC, CurseForge, ATLauncher, GDLauncher, Modrinth App, Official Minecraft, Lunar, Feather, Badlion, Dawn, FastClient, TLauncher, and Legacy Gala Client.
- Curated Custom Themes & In-Game Sync: Added 6 GPU-optimised Gala Custom Themes in Settings -> Appearance that apply cleanly across both the launcher and your in-game Gala Client Fabric HUD.
- Changelogs, Store, Partnered Servers & Discord: Added the full Gala Client changelog history page, Gala Store and Partnered Servers Coming Soon modals, official Discord shortcut, and rich visual Gala News.

### Fixes
- Native Fullscreen & Window Controls: Restored macOS native Close, Minimize, and Fullscreen traffic-light controls cleanly on the Gala Client titlebar.
- Gala Account Sign-In & Friends: Wired exact galaclient.com browser handoff and Friends request/accept/remove endpoints, fixing the sign-in error toast.

## 0.6.0-dev.1

**Next-Gen Gala Client Engine & Automatic Legacy Migration** (2026-11-18)

### Features
- Automatic Data Migration: Existing Gala Client instances, worlds, mods, resource packs, shaders, configs, settings, and Microsoft Minecraft accounts migrate automatically on update with zero data loss.
- Native 3D Skin Selector & Full Mod Browser: Built-in high-speed instance manager, interactive 3D Skin Selector, and direct Mod/Modpack/Shader/Resource Pack discovery.
- Zero Third-Party Ads: Completely removed upstream third-party ad webviews and upsells in favor of Gala-owned content.

## 0.5.0-dev.3

**Gala Account Free Mode Integration & Account Polish** (2026-11-18)

### Features
- Free Mode Sign-In: Replaced legacy email binding in Free / Cracked Mode with a clean Sign in with Gala Account card and Create one for free link.
- No Minecraft License Guidance: Signing in with a Microsoft account that does not own Minecraft Java or Bedrock now offers one-click Free Mode plus a direct Create a Free Gala Account option for friends, chat, and giveaways.

## 0.5.0-dev.2

**Tasks Popover, Create Instance Modal, Browser Gala Auth & Verified MC Chat** (2026-11-18)

### Features
- Tasks & Downloads Popover: Clicking the downloads icon in the top bar opens a live Tasks list showing Minecraft version downloads, mods, modpacks, resource packs, shaders, and created instances with progress bars, timestamps, and Clear all.
- Create Instance Modal: Clicking + in the left rail or + New instance on Home opens the Create instance dialog with live Modrinth search, Custom setup (Vanilla, Fabric, Forge, NeoForge, Quilt), Start from mod/modpack, Upload modpack, and Import instance.
- Browser-Based Gala Account Auth: Sign in or create a Gala Account on galaclient.com/auth with Google, Microsoft, Discord, Passkey, or Email and Password while choosing your own unique Gala Username with live availability checking, plus link additional providers anytime in Account Settings.
- Left Rail Gala Account Menu: Added the bottom-left Gala Account button with quick links to View profile, Manage Gala Account, Add a friend, Switch account, and Sign out.
- Verified Microsoft Direct Chat & Email-Wired Reports: Chat directly with Gala Accounts (purple G icon) and verified Microsoft Minecraft accounts (Minecraft Grass Block icon in front of their name). DMs and reports require signing in with a Gala Account or verified Microsoft account and are wired directly to your verified email.
- Branding & Polish: Top titlebar now displays the purple G icon with Gala Client, matching the updated header and footer across galaclient.com.

## 0.5.0-dev.1

**Gala Client (Dev), Gala Accounts & 3-Column Desktop Shell** (2026-11-18)

### Features
- Gala Client (Dev) Testing Channel: Isolated side-by-side dev build (org.stsstudio.gala.dev) with its own DEV badge and latest-dev.json update stream so the dev team can verify changes before pushing to live players.
- Gala Accounts (Email + 1 Unique @GalaUsername): Sign in with email verification and claim one permanent unique Gala Username for Friends, Gala Chat, NexGems, Giveaways, Beacon Cloud, and sync while freely switching Java, Bedrock, and Offline Minecraft accounts underneath.
- Visual Account Differentiation & Hover Tooltips: Gala Accounts are marked everywhere with the purple G logo and @username, while Minecraft Accounts use the Minecraft Grass or Bedrock block icon and IGN, with hover tooltips explaining each identity.
- 3-Column Desktop Shell & Persistent Right Rail: Added a unified top bar with Back and Forward navigation history, active page breadcrumb, downloads status, and running instances pill, paired with a persistent right rail showing Playing as, live Gala Friends, News, and Beacon Hosting.
- Left Navigation Rail: Streamlined vertical navigation with Discover, Skin selector, Library, quick-launch instance shortcuts, and a one-click Create Instance button.

## 0.4.175

**Skin Selector, Full Modrinth Browser & Windows 8 GB Performance Overhaul** (2026-11-18)

### Features
- Skin Selector: Added a full Skin Selector inside Wardrobe with an interactive 3D rotatable preview, nametag display, drag-and-drop PNG upload, Minecraft username skin import, saved skins library, and all 9 native Minecraft default skins (Steve, Alex, Ari, Efe, Kai, Makena, Noor, Sunny, Zuri).
- Full Open-Source Modrinth Browser: Discover now connects live to all Modrinth Mods, Modpacks, Resource Packs, and Shader Packs with server-side search, filters, List and Grid views, screenshot galleries, version picker, and direct installation into any profile.
- One-Click FPS Optimization Pack: Install Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast, Dynamic FPS, and ModernFix straight into any profile in one click, with automatic Fabric loader setup for Vanilla profiles.
- Bedrock 26.63 macOS Support: Added Minecraft Bedrock 26.63 support on macOS with automatic fallback to 26.62 when Play store packages are still rolling out.
- Clean Flat Gala UI & Instant Tab Switching: Upgraded the sidebar, 2-column Jump Back In Home grid, Library profile cards, and Discover view to GPU-light flat charcoal surfaces with instant zero-delay tab switching and the crisp purple G logo everywhere.
- Wardrobe Cleanup: Removed placeholder screenshot items from Wardrobe Cosmetics and kept a clean Coming Soon state while native 3D models and textures are finalized.
- In-Game Client, Partner Servers & Giveaways: Automatic Mojang username skin resolution for offline accounts, updated Partnered Servers launch modal, cleaner Giveaways UI with hover tooltips, and purple Gala wordmark in-game.

### Fixes
- Windows 8 GB Laptop Freezes & Lag: Removed elevated JVM process priority that starved the Windows desktop, added safe 4 to 8 GB Windows RAM clamping and low-RAM G1GC flags, batched startup log streaming, paused idle 3D WebGL on low-RAM Windows devices, and removed heavy blur overhead.

## 0.4.170

**Connected Accounts Status Alignment & Preparation** (2026-11-16)

### Features
- Connected Accounts Status: Marked all profile connected accounts (Discord, Modrinth, Twitch, X, YouTube, TikTok, Instagram) as Coming Soon across the community view and website while official verification pipelines are finalized.

## 0.4.169

**Sidebar Icon Restoration, Bedrock 1.26.62 Stability Ceiling & Rebranded Bedrock Pack** (2026-11-16)

### Features
- Bedrock 1.26.62 macOS Support: Calibrated the stable Bedrock ceiling to official Google Play release 1.26.62.1 (code 972606201), eliminating phantom version symlinks and profile version mismatches.
- Bedrock Pack Rebranding: Updated the bundled Bedrock resource pack, custom HUD watermark, and title screen branding to Gala Client.
- Website Brand Typography: Deployed a high-contrast geometric vector wordmark with bold white contours and solid white accents for crisp readability across dark and light displays.

### Fixes
- Launcher Sidebar Mark: Restored the signature 3D purple ribbon G emblem in the navigation sidebar, ensuring crisp and vibrant visibility at all UI scale factors.

## 0.4.168

**Client-Wide Theme Accents, Account-Isolated Chats, Scroll Bounds, and Zero-Downtime Discord SMP Relay** (2026-11-16)

### Features
- Client-Wide Theme Styling: Extended active Gala Theme colors dynamically across all UI screens, including Singleplayer, Multiplayer, Mod Menu, Settings, Report, and Icon buttons.
- Zero-Downtime Discord SMP Chat Bridge: Deployed high-performance Redis pub/sub chat bridge syncing IN and EU regional chat with live player count topics in #smp-chat and #live-chat.

### Fixes
- Per-Account Chat Isolation: Client chats, contacts, archives, and block lists are now strictly isolated per Minecraft account profile, preventing cross-contamination between different player accounts.
- Chat Scroll Clamping: Fixed issue allowing chat to scroll up into blank space when messages fit inside viewport. Short chats start cleanly from top with zero scroll offset.
- Theme Studio Scissor Test: Eliminated button bleed on theme scroll items by detaching from Screen renderables and enforcing strict scissor and header/footer occlusion.

## 0.4.167

**Minecraft 26.3 Sodium Mixin Fix, Theme Studio Layout & Scissor Guards, and Bedrock 1.26.60 Alignment** (2026-11-16)

### Features
- Gala Gold Premium Themes: Reinforced theme ownership gates so 24K Golden Emperor and future premium styles remain locked until purchased with Gala Gold, preventing unowned activations.

### Fixes
- Minecraft 26.3 Startup Crash: Fixed MixinTargetAlreadyLoadedException in Fabric Loader preLaunch stage with Sodium by replacing early classloading with safe resource resolution.
- Theme Studio Button Overlap: Fixed floating Apply and Unlock buttons encroaching over the header and footer bars when scrolling. Applied tight scissor viewports and layered header/footer bars.
- Bedrock macOS Profile Alignment: Unified default profiles to verified Bedrock release 1.26.60.4, eliminating speculative version download errors on Google Play.

## 0.4.166

**Login Streamline, Chat Button Alignment & Scroll Fix, and Bedrock Fallback Stability** (2026-11-16)

### Features
- Streamlined Free Login: Removed Discord account linking from the Free/Cracked login card, keeping login clean and focused on Minecraft username and email verification.

### Fixes
- Chat Header Button Alignment: Completely eliminated text collision between the archive/contact title and action buttons (Restore, Save, Clear, Block, Report), applying clean truncation and scissor guards.
- Chat Empty Scroll Bug: Fixed issue where chat allowed scrolling into blank void when messages fit inside viewport. Short message threads now render smoothly anchored with zero unnecessary scrolling.
- Bedrock macOS Fallback: Added automatic graceful fallback on macOS when Google Play returns status errors for speculative releases, seamlessly defaulting to verified 1.26.60.4.

## 0.4.165

**Per-Account Chat & DM Isolation, Self-Contact Fix, and Message Persistence** (2026-11-16)

### Features
- Per-Account Chat Isolation: In-game Gala Chat now strictly isolates contacts, messages, blocked users, and archives by account scope (verified email, Microsoft UUID, or cracked username).
- Active Chat Persistence: All direct messages sent and received in-game now persist reliably to disk under the active account
- Account Scope Indicator: The chat header now displays an active account badge indicating private session isolation.

### Fixes
- Self-Contact Removal: Filtered out current player identity from contact lists so users never see themselves as an active contact.

## 0.4.164

**Theme Studio Scroll & Alignment Fix, In-Game Store Coming Soon** (2026-11-16)

### Features
- In-Game Gala Store Coming Soon: Overhauled in-game store screen to a clean preparation view detailing upcoming capes, animated titles, and cosmetics.

### Fixes
- Theme Studio Scissor Bounds: Scissored Apply and Unlock buttons inside the list viewport, preventing buttons from overlapping the header bar or borders when scrolling.
- Theme Studio Description Alignment: Clamped description and title widths to ensure text never overlaps the Active badge or action buttons.

## 0.4.163

**Community Profile Fix, Bedrock 1.26.60 Stability & Direct Ticket Email Wiring** (2026-11-16)

### Features
- Gala Tickets Email Wiring: Eliminated access codes at galaclient.com/tickets. Reports are wired to your verified email with timeline responses and direct ticket links.
- Web Sign-In Modernization: Streamlined web login options to verified Microsoft authentication and direct Email one-time passcode.

### Fixes
- Community Profile Stability: Resolved missing TrophyCupIcon reference error when browsing player lifetime statistics in Community view.
- Bedrock Edition Launch Stability: Reverted speculative Google Play version code to verified release 1.26.60.4, preventing download status error 2 on macOS.

## 0.4.162

**Community View Fix, In-Game Ticket Reports & Cracked Account Security** (2026-11-16)

### Features
- In-Game Report System: Added in-game report dialog in Gala Chat with violation category selection, extra details, chat log attachments, and instant ticket generation.
- Gala Tickets Portal: Launched galaclient.com/tickets with verified email wiring, timeline replies, and Microsoft account linking.
- Cracked User Security & DM Gating: Gated in-game direct messages and reports behind email verification. Prevents unauthorized users from impersonating claimed accounts.
- 2FA & Password Protection: Added account password setup and optional 2-Factor Authentication OTP for offline players.
- Wardrobe & Cosmetics Isolation: Cosmetics, gold, and titles for cracked users are strictly wired to verified emails.
- Staff Moderation Portal: Secure admin dashboard with whitelisted staff email OTP authentication.
- Gala Theme Studio: Added interactive theme picker screen with palette artwork, live animation previews, and instant theme switching.
- Visual Theme Picture Card: Replaced plain title-screen button with an interactive Theme Card displaying active theme artwork and colors.
- Client-Wide Dynamic Theming: Client buttons, mod menus, chat bubbles, active cards, and scrollbars now dynamically inherit the active theme accent.
- Gala Gold & Premium Themes: Added Gala Gold player currency with 500 Gold welcome balance and exclusive themes including Golden Emperor and Solar Ember.
- Automated Discord Account Linking: Replaced manual username typing with a direct Discord authorization button that automatically links and verifies your tag.
- Bedrock 1.26.63 macOS Support: Confirmed latest Bedrock 1.26.63.1 runtime gating across Apple Silicon and Intel hardware.

### Fixes
- Community View Stability: Fixed missing icon reference crash when opening Community Profiles.
- Chat Scroll Bounds Fix: Fixed bug allowing scrolling when there are no messages or when chat history fits inside the window.
- Chat Header Button Alignment: Repositioned Saved view Restore button and chat action buttons to eliminate text overlap with player names and archive titles.

## 0.4.161

**Live Account Switcher, Multi-Theme Engine & In-Game Chat Tools** (2026-11-16)

### Features
- In-Game Account Switcher: Real-time right-side drawer with active green card, avatar extraction, and live Minecraft session swapping without restarts.
- + Add Offline Account: Create and swap into offline usernames directly in-game with instant accounts.json launcher sync.
- Background Themes: Added Nether, End, Sakura, and Sculk animated themes to the client title screen.
- Gala Client Branding: Polished title lockup typography on the launch screen.
- In-Game Chat Tools: Added message deletion, export/save deleted chats, and player block options to Gala Chat.
- Discord Rich Presence: Rebranded activity to Gala Client with direct link to galaclient.com.
- Bedrock 26.63 Launch: Updated macOS runtime handling for Bedrock 26.63.
- Unified Profile View: Removed legacy modal and made the interactive community profile drawer smoothly scrollable.

### Fixes
- Fixed MC Settings OptionsScreen crash and title-screen HudElements NPE on Minecraft 26.2 and 26.3.

## 0.4.160

**Wardrobe Pose, Real Socials Verification & Server DNS Ownership** (2026-11-16)

### Features
- Replaced editable handle typing with real verified linking flows across Discord, TikTok, YouTube, Twitch, X, Modrinth, and Instagram.
- Discord linking now uses /link-profile bot codes to securely bind verified Discord tags and avatars.
- Rebranded server ownership verification to custom _gala-verify DNS TXT records.

### Fixes
- Fixed Wardrobe 3D character motion to remain standing still in the natural idle pose matching Home screen.
- Resolved MC 26.2/26.3 RenderPipelines GUI_TEXTURED cross-version rendering crash on launch.

## 0.4.159

**Mod Manager & Game Client Stability** (2026-11-15)

### Features
- In-game Gala Client automatically adapts between Minecraft 26.2 and 26.3 input systems.
- Verified launcher social links with 3D STS Studio branding.

### Fixes
- Fixed crash when opening the + Add Mods screen from the dashboard.
- Fixed game startup crash on Minecraft 26.2 caused by InputConstants field incompatibility.

## 0.4.158

**Theme Studio Customizer, Multi-Instance Controls & Session Keepalive** (2026-11-15)

### Features
- Theme Studio: Added interactive left drawer customizer with presets (Solar Ember, Gala Amethyst), solid/gradient/stripes container modes, custom fonts, border styling, and animation toggles.
- Microsoft Session Keepalive: Fixed token expiration calculation using Mojang 24h validity and persistent disk backup (accounts.json) so login sessions persist for months.
- Running Instance Red Stop Button: Active running profiles show a bold card with glowing red stop button and 
- Character Profile Navigation: Clicking the center 3D avatar on the home dashboard opens the player community profile directly.
- Bedrock 26.60 & BreezeMC Stats: Confirmed latest Bedrock 1.26.60.4 support with native libpairipcore symbols and finalized BreezeMC stats integration across community directory.

## 0.4.157

**Active Instance Controls & Bedrock 26.60** (2026-11-15)

### Features
- Multi-Instance & Red Stop Button: When an instance is running, the sidebar and profile cards show an active glowing red stop button with an instant 
- Bedrock 1.26.60 Support: Added full support and runtime gating for Bedrock 1.26.60 (latest APK on Google Play) across Apple Silicon and Windows.
- Community Directory: Live 3-column directory of network players with instant search, player cards, and BreezeMC match stats.
- Silent Microsoft Session Keepalive: Stored refresh tokens now silently renew expired tokens before launch so sessions stay alive for months without re-authenticating.
- Email OTP Verification: Account linking now features a secure 6-digit OTP verification flow to verify player email ownership.

## 0.4.156

**In-Game Client Rebrand & Polish (v0.2.0)** (2026-11-14)

### Features
- Nexus to Gala Rebrand: Updated main menu wordmark, version watermark, HUD overlays, and pause menu to Gala Client branding.
- In-Game Gala Chat & DMs: Unlocked the top-right Chat button on the main menu into an active in-game messaging interface. Chat with friends and receive DMs directly from inside Minecraft without tabbing out.
- Fluid UI Motion & Micro-Animations: Replaced static button state changes with smooth easing animations: dynamic hover interpolation, subtle +2px horizontal shift, and glowing border accents.
- Account-Aware Presence: Your in-game player profile automatically syncs with your active launcher account.
- Isolated Multi-Account DMs: Dedicated local storage and API token scoping per account UUID: switching between accounts never leaks chats or contacts.
- DM & Message Reporting: Added one-click message-level and conversation-level report buttons directly connected to STS Studio moderation.
- Community Profile Integration: Direct integration with galaclient.com/community/profile/ with Discord identity privacy for Free accounts and instant link sharing.
- Android Architecture: Support pipeline for dual Java + Bedrock runtime engines.
- iOS Architecture: Dedicated native Bedrock client runtime.
- Mobile-First Orientation: Vertical UI flow with touch-friendly navigation, quick-access DMs, and server controls.
- Auto-Update Delivery: Background SHA-1 verified hot-patching for client jars on launch.

### Fixes
- Fixed UI Overlaps: Resolved left corner clipping against the launcher sidebar and eliminated opening flicker.

## 0.4.155

**Cloud Queue Browser Redirect Fix** (2026-11-11)

### Features
- Removed unused ad-timer background state updates while waiting in the cloud server queue modal.

### Fixes
- Fixed cloud server queue verification and server settings browser links so every redirect opens the ad-supported queue page at galaclient.com/beacon/queue instead of landing pages without ads.

## 0.4.154

**Crash Fixes & Launch Reliability** (2026-11-10)

### Features
- Crash reports now attach native JVM crash dumps and recent crash logs automatically for faster troubleshooting.
- Removed expensive multi-pass backdrop blurs on Windows WebView2 and trimmed heavyweight blur layers across launcher cards for higher UI responsiveness and smoothness.
- Paused 3D skin rendering and decorative animations automatically when minimized, offscreen, or while Minecraft is running so your game keeps maximum FPS.
- Batched live game console log streaming, isolated countdown timers, cached Fabric performance mod checks for 24 hours, and replaced the remaining legacy emojis with outline icons.

### Fixes
- Fixed crashes on custom Fabric profiles caused by missing Fabric API or outdated Fabric Loader versions, and automatically install required mod dependencies.
- Fixed native startup crashes on Windows by clamping Java memory to physical RAM, preferring discrete GPUs, recovering to windowed mode after fast crashes, and removing unsafe memory pre-touch flags.
- Fixed expired Microsoft session errors on premium servers by validating and refreshing account tokens automatically before launch.

## 0.4.153

**Clean Chats & Friends Icons** (2026-11-10)

### Features
- Replaced legacy emojis in the Chats and Friends window and header with crisp outline speech-bubble, group, friend, search, and action icons.

## 0.4.152

**Official Gala Client Authentication Restored** (2026-11-09)

### Features
- Graceful handling and clear guidance for accounts during Mojang

### Fixes
- Restored Gala Client

## 0.4.151

**Microsoft Authentication & Account Management Fixes** (2026-11-09)

### Features
- Added quick-remove logout buttons directly inside the Home account switcher dropdown so any account can be removed in one click.

### Fixes
- Restored official Mojang-approved Microsoft authentication so premium accounts join online-mode servers (Hypixel, BreezeMC) seamlessly without session verification errors.
- Fixed logout so signing out of an account completely removes it from the saved accounts switcher rather than keeping it saved.

## 0.4.145

**Stability, Protocol Interception & Release Parity** (2026-11-09)

### Features
- Updated release pipelines with automatic storage hygiene and simultaneous macOS and Windows builds.
- Refined settings operational controls, UI scaling, and mods catalog navigation.

### Fixes
- Prevented internal webview routes from triggering external browser windows on Windows and macOS.

## 0.4.144

**Windows Stability & Modern UI Enhancements** (2026-11-08)

### Features
- Refactored Gala Settings into a clean modal overlay with real-time operational controls and native UI scaling.
- Updated official Gala Client application logos and desktop icons across all platforms.
- Refined the performance engine panel and giveaway status indicators.

### Fixes
- Fixed Windows WebView2 internal protocol handling so launcher pages and modals never open external browser errors.
- Pinned the filter sidebar in the Mods view so category filters stay in view while scrolling.

## 0.4.141

**Gala Client & Cloud Server Hosting** (2026-11-07)

### Features
- Official rebranding across the entire application to Gala Client.
- Cleaned partner placements and unified styling with STS Studio ecosystem.

### Fixes
- Strict Gala+ account verification from backend with zero false positives. Free accounts accurately show Start Server and open the 5-digit queue code modal.

## 0.4.140

**Official Gala Client Rebrand** (2026-11-07)

### Features
- Official Gala Client rebrand: desktop naming updated to Gala Client across all windows, HUD customizers, and menus.
- Preserved dedicated advertisements rail featuring verified partner placements.
- Updated BreezeMC Network partnership branding and cleaned out non-partner entries.
- Unified Java and Bedrock account management matching the official Gala web portal.

## 0.4.138

**Gala 4-Tab Mods Catalog & Server Plugins Browser** (2026-11-06)

### Features
- Gala 4-Tab Mods Catalog: Mods, Modpacks, Resource Packs, and Shader Packs with 1-click install.
- Deep multi-category filter sidebar with Game Versions (26.3 - 1.8.9), Mod Loaders, Categories, Environment, and License.
- Curated Server Plugins catalog featuring 20 top plugins for Paper/Purpur/Spigot local and cloud servers.
- Gala Settings rebrand complete with zero emojis and clean appearance controls.

## 0.4.137

**Gala Client Full Rebrand & Enhanced Experience** (2026-11-06)

### Features
- Official Gala Client rebrand across macOS application bundle, Dock, Gala Settings, and Bedrock engine gala13.
- Gala Quick Play button placed directly below Settings in the sidebar for immediate one-click launch.
- Redesigned Beacon Cloud Hosting dashboard with real-time CPU, Memory, TPS, and player metrics.
- Server deletion modal with customizable backup checkboxes (World Saves, Plugins, Configs, Player Data) and direct .zip download.
- Gala Gold accounts enjoy 100% ad-free experience. Non-Gold queue ads run strictly during allocation and stop immediately upon finish.
- Remote-configurable Coming Soon modal overlays for Community, Store, and Wardrobe with direct Discord connection.

## 0.4.136

**Cloud Hosting & Sponsor Ad Network** (2026-11-06)

### Features
- Expanded cloud queue partner ad wall on ads.stsstudio.org with 40+ high-CPM verified sponsor placements and 10-second auto-rotation.
- Integrated live launcher queue modal ad iframe pointing directly to dedicated ads.stsstudio.org isolated origin.
- Instant browser redirection to ads.stsstudio.org upon starting cloud hosting allocation queue.

## 0.4.135

**Cloud Hosting & Connectivity** (2026-11-06)

### Features
- Connect on this PC now directly connects via local loopback for zero-latency gameplay.

### Fixes
- Fixed cloud server hostname resolution: all servers now reliably route via stealthesleep.com with full global DNS support.
- Fixed cloud server backend execution: Paper server process and high-speed TCP tunnel now spawn automatically upon queue or VIP deploy.
- Optimized Discord support ticket modal response times to prevent application timeout errors.

## 0.4.134

**Hosting & Server Management** (2026-11-06)

### Features
- Interactive Server Deletion and Backup modal: Save world data, plugins, configs, and player saves before deleting any local or cloud server.
- Cloud server allocation queue updated to 3 minutes with single-task ad verification.
- Added all Minecraft versions from 26.3 down to 1.8.9 to cloud hosting deploy selector.
- GALA+ VIP Instant Deploy: Zero-queue, ad-free instant startup for members and owners.
- Clean profile sharing link direct to galaclient.com/profile/username.
- Cleaned up bottom sidebar rail to focus exclusively on launcher settings.

## 0.4.132

**Startup & Performance** (2026-11-01)

### Features
- Removed startup loading screen completely for instant launch straight to the home interface.
- Minecraft 26.3 now launches in comfortable centered windowed mode matching 26.2.
- Cloud server startup requires both the 1-minute countdown queue and 5 verified ad tasks, checking actual completion before allocation.
- Subdomain availability verification now validates custom addresses like local hosting before creation.
- Direct checkout button with 20% discount code NEXUS20 for instant server provisioning.
- Native bridge intercepts ad links and redirects, opening them smoothly in your OS default browser instead of the launcher webview.
- Added Theme Studio and Universal GUI Layout Editor to customize accents, card surfaces, borders, and in-game HUD positioning.

## 0.4.130

**Nexus+ Membership** (2026-10-28)

### Features
- Introduced Nexus+ Membership ($10/mo): instant zero-queue cloud server allocation, 100% ad-free experience across the launcher, early access to client updates, and 1,000 NexGems credited monthly.
- Cloud server creation now provides two root domain options: beaconhosting.org and stealthesleep.com.
- Shortened free server queue to 1 minute and replaced embedded ads with 5 LootLabs sponsored browser tasks for instant queue bypass.

### Fixes
- Fixed checkout opening by launching directly in your default browser with an in-app fallback window.

## 0.4.129

**Beacon Cloud Hosting** (2026-10-28)

### Features
- Free 24/7 dedicated 4 GB DDR5 cloud Minecraft server creation and management across 3 dedicated AMD EPYC pool nodes (London, Frankfurt, New York).
- Full launcher panel controls for cloud servers: live interactive server console with PaperMC commands, instant subdomains (<subdomain>.beaconhosting.org), Bedrock Geyser crossplay (UDP 19132), and process controls.
- Free queue allocation system with 10x Monetag sponsored ad rotation cycling every 15 seconds during the 2.5-minute hardware boot sequence.
- Integrated instant checkout wired directly to PayNow in USD with one-click modal opening, zero emojis, and streamlined Buy actions.
- Bedrock 1.26.60 is now available for macOS players across Apple Silicon and Intel hardware.

## 0.4.128

**Bedrock Engine & macOS** (2026-10-28)

### Features
- Bedrock now supports version 1.26.60 for Mac users on Apple Silicon and Intel macOS.
- Restored Monetag network advertisement placements across the launcher ad rail and embedded live ad display into the cloud server startup queue.

## 0.4.123

**Advertisements** (2026-10-18)

### Features
- The advertisement rail now holds four slots instead of one, and every one of them is a real advertisement. The Beacon Hosting, Nexus Pass and Watch and Earn cards that used to sit in it have moved to the Home screen, under From Nexus, where our own things belong.

### Fixes
- Advertisements are no longer cut off at the edges. The rail is wide enough for a full banner, and the banner is scaled to fit whatever width it has instead of having its right side and bottom clipped.
- The Console and Chat buttons no longer sit on top of the advertisement rail. They stay with the launcher, to the left of it.

## 0.4.122

**Advertisements** (2026-10-18)

### Features
- The advertisement rail now appears on every page instead of only Partner Servers, and it is wider so the cards are easier to read.

## 0.4.121

**Home and local servers** (2026-10-18)

### Features
- The sponsored panel is back on the Home screen. It is what pays for the launcher, the updates and the wardrobe staying free, and it never reads your account, your worlds or your mods.

### Fixes
- On Windows, starting or stopping a local server no longer flashes black console windows on your desktop.

## 0.4.118

**Giveaways Verification Fixes** (2026-10-11)

### Fixes
- Routed Email code verification and Discord OAuth linking through the native launcher networking stack so verification requests and browser redirects never fail with WebView CORS errors.
- Fixed giveaways showing as already entered before completing Email and Discord verification.

## 0.4.117

**Giveaways Verification** (2026-10-11)

### Features
- Added 6-digit email verification code flow (just like AuthUI on the server) when linking your email in the Giveaways tab.
- Added one-click Link Discord & Join Server verification that opens Discord OAuth, verifies your Discord account, and joins you to the STS Studio Discord server.

## 0.4.116

**Giveaways & Account Linking** (2026-10-11)

### Features
- Launched the 1,000 NexGems Mega Giveaway with direct Email and Discord account linking right inside Nexus Launcher.
- Giveaways now sync live from the remote server, allowing new prize pools and updates without requiring a launcher update.

## 0.4.115

**Server Hosting & Client Stability** (2026-10-11)

### Features
- When launching a server for the first time, buttons and badges now clearly display Downloading Server instead of Starting, preventing duplicate clicks while the Minecraft jar downloads.

### Fixes
- Resolved session lock collisions and world connection errors on Minecraft 26.3.

## 0.4.114

**Local Hosting & Plugins Marketplace** (2026-10-11)

### Features
- Local servers now connect a live public tunnel on stealthesleep.com when running, while showing your real local and LAN addresses and honest tunnel status.
- The Create server window now inherits your active dark custom theme with purple accent sliders and unified stealthesleep.com hostnames.
- Nexus Plugins Marketplace purchases now run through real NexGems and PayNow checkout with verified JAR delivery straight to your server plugins folder.

### Fixes
- Locked the official NexGems icon across all custom themes and disabled dragging on all NexGems badges.

## 0.4.113

**Wardrobe & Cosmetics** (2026-10-11)

### Features
- Added Cosmetic Sets and Pets tabs to the Wardrobe so you can preview, equip, and manage your owned armor outfits and account pets.
- Replaced all emoji and text glyph icons across the launcher with a unified minimal vector icon set and clean status pills.
- Server hosting tabs now fill the full workspace height and inherit your active custom theme colors, borders, and surface styles.
- Live GUI edit mode now lets you select, drag, and resize any button or card anywhere in the launcher.

## 0.4.112

**Local Server Hosting** (2026-10-11)

### Features
- The Nexus local server panel now reports live CPU, memory, and disk usage from your running server process along with real connected players and operators.
- Plugin and mod browsers inside local server hosting now search and install real Modrinth releases, and the Nexus Plugins Marketplace uses a unified Buy window with NexGems and PayNow checkout.
- Network settings now display your real local and LAN server addresses alongside port forwarding instructions.
- Every Home screen section can now be grabbed anywhere, dragged within screen bounds, and resized with a scale slider, corner handle, or scroll wheel.
- Changes made on the In-Game Client HUD canvas now save directly to your Nexus Client configuration.

## 0.4.111

**Local Server Hosting** (2026-10-10)

### Features
- Full Nexus local server panel inside the Hosting tab: live CPU, RAM and player graphs, console log viewer with filters, built-in file manager and code editor, startup flags and server.properties editor, player moderation, ZIP backups, schedules, and local network addresses.
- Nexus Plugins Marketplace inside the server Plugins tab: browse and install official STS Studio plugins using PayNow or NexGems, with one-click delivery straight to your server
- Theme Customizer and GUI Layout Editor for personalizing your launcher colors, backdrops, and home layout.
- Giveaways tab in the sidebar to enter active community giveaways directly from the launcher.
- Expanded Mods browser, Profiles organizer, and Home dashboard header.

### Fixes
- Fixed a crash when opening Video Settings, Mod Settings, or the Store in Minecraft 26.3.
- Fixed opening the screenshots folder, Discord link, and All Game Settings screen in Minecraft 26.3.

## 0.4.110

**Bedrock Edition** (2026-10-02)

### Features
- If you play Bedrock, the launcher now keeps its engine up to date by itself in the background, so Play no longer has to wait for it. A short notice tells you when a new engine is ready.
- It never updates while Bedrock is open, waits when you are on a phone hotspot or Low Data Mode, and tries again later if the download fails. Your current engine keeps working until the new one is fully in place.
- If you press Play while that update is running, Play waits for it instead of downloading the engine a second time.
- Settings shows which Bedrock engine you have, next to the launcher version.

## 0.4.109

**Bedrock Edition** (2026-10-02)

### Features
- While the engine updates, a notice shows how far along it is, with a Cancel button.
- 1.26.50 and newer show up in the version list as soon as the engine update for them is out.
- Default profile names use a dot instead of a long dash, for example Default · 26.3.

### Fixes
- Picking 1.26.52.3 no longer starts 1.26.45.1 when a Bedrock engine update is waiting. Play updates the engine first, then starts the version you picked.
- If that update fails, the launcher tells you in plain words and offers a Retry button.

## 0.4.108

**Bedrock Edition** (2026-10-02)

### Features
- Bedrock now goes up to 1.26.52.3, the newest release.
- 1.26.50 and newer unlock as soon as the Bedrock runtime has updated itself. Until then the newest you can play is 1.26.45.1.
- A hostname is now optional, so you can always create a local server.
- Your hostname is tied to your Minecraft account, so nobody else can claim or release it.
- Names like play, store and hub are reserved and can no longer be taken.
- The server log shows the exact address your server is listening on.
- A new What
- Every release now has its own notes, marked New, Improved or Fixed. Pick a version to read what changed in it.
- The What

### Fixes
- If you pick a version your runtime cannot run yet, the launcher starts the newest one it can and tells you to update, instead of crashing at startup.
- When free stealthesleep.com addresses are not available, the hostname box hides instead of blocking Create.
- Deleting or renaming a server frees its old hostname.
- Settings shows the real launcher version and your operating system.

## 0.4.107

**Server Hosting** (2026-09-23)

### Fixes
- The Create button waits until the hostname check has finished, so you cannot create a server with an unchecked name.

## 0.4.106

**Launcher** (2026-09-23)

### Features
- New purple Nexus loading screen when the launcher starts.

### Fixes
- Fixed the layout of the hostname window.

## 0.4.105

**Server Hosting** (2026-09-23)

### Features
- New Join Server button that connects you straight to your local server.
- Copy your server
- Hostnames are cleaned up automatically so only valid characters are used.

## 0.4.104

**Sign In** (2026-09-22)

### Features
- Free / Cracked mode is back in the sign in window.

## 0.4.103

**Sign In** (2026-09-22)

### Features
- Signing in now uses the official Microsoft login.
- Beacon Hosting shows its real logo, and its card links to Beacon Hosting.
- With Nexus Client turned on, the version picker only lists versions the client supports.

### Fixes
- Changing the version now launches that version instead of the last selected instance.

## 0.4.102

**Profiles** (2026-09-22)

### Features
- Java and Bedrock profiles both use the clean Nexus N icon.

## 0.4.101

**Home** (2026-09-22)

### Fixes
- Fixed the Bedrock Play button on the Home screen.

## 0.4.100

**Home** (2026-09-22)

### Features
- New default background on the Home banner.
- The Play button shows Download, Downloading and Launching while it works.
- The version picker uses readable names and marks the versions you already have.
- Removed the online player counter.
- BreezeMC now uses its new address, play.breezemc.fun.
- Updated Nexus Client for Minecraft 26.3.

### Fixes
- Fixed a crash on the Home screen.

## 0.4.98

**Minecraft 26.3** (2026-09-22)

### Features
- Minecraft 26.3 is supported everywhere in the launcher.
- New local servers start on 26.3 by default.

## 0.4.97

**Nexus Client** (2026-09-22)

### Features
- Nexus Client runs on Minecraft 26.3.

## 0.4.96

**Profiles** (2026-09-22)

### Features
- Exported profiles are saved as .nexuspack files.