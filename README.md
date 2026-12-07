<a name="top"></a>

<p align="center">
  <img src="https://zyro-client.pages.dev/assets/brand/banner-original-size.png" alt="Zyro Client - Built for speed. Made to play." width="100%">
</p>

<p align="center">
  <b>A fast, native Minecraft launcher written in Rust.</b>
</p>

<p align="center">
  <a href="https://zyro-client.pages.dev">🌐 Website</a> &nbsp;·&nbsp;
  <a href="#features">✨ Features</a> &nbsp;·&nbsp;
  <a href="#status">🗺️ Status</a> &nbsp;·&nbsp;
  <a href="#build">🔨 Build</a> &nbsp;·&nbsp;
  <a href="#usage">🚀 Usage</a> &nbsp;·&nbsp;
  <a href="#under-the-hood">⚙️ Under the hood</a> &nbsp;·&nbsp;
  <a href="#faq">❓ FAQ</a> &nbsp;·&nbsp;
  <a href="#contact">📬 Contact</a>
</p>

<p align="center">
  <a href="https://zyro-client.pages.dev"><img src="https://img.shields.io/badge/website-zyro--client.pages.dev-087BFF?labelColor=03050D" alt="Website"></a>
  <img src="https://img.shields.io/badge/language-Rust-00C9F2?logo=rust&logoColor=F5F7FA&labelColor=03050D" alt="Rust">
  <img src="https://img.shields.io/badge/UI-egui-087BFF?labelColor=03050D" alt="egui">
  <img src="https://img.shields.io/badge/license-proprietary-0752D8?labelColor=03050D" alt="Proprietary license">
  <img src="https://img.shields.io/badge/status-in%20development-A8AFBE?labelColor=03050D" alt="In development">
</p>

<table align="center">
  <tr>
    <td align="center" width="180">
      <img src="https://zyro-client.pages.dev/assets/brand/feature-fast-icon.png" width="64" alt="Fast"><br>
      <b>FAST</b><br>
      <sub>Engineered for performance</sub>
    </td>
    <td align="center" width="180">
      <img src="https://zyro-client.pages.dev/assets/brand/feature-lightweight-icon.png" width="64" alt="Lightweight"><br>
      <b>LIGHTWEIGHT</b><br>
      <sub>Low resource usage, maximum speed</sub>
    </td>
    <td align="center" width="180">
      <img src="https://zyro-client.pages.dev/assets/brand/feature-reliable-icon.png" width="64" alt="Reliable"><br>
      <b>RELIABLE</b><br>
      <sub>Stable updates and smooth experience</sub>
    </td>
    <td align="center" width="180">
      <img src="https://zyro-client.pages.dev/assets/brand/feature-secure-icon.png" width="64" alt="Secure"><br>
      <b>SECURE</b><br>
      <sub>Your account. Your data.</sub>
    </td>
  </tr>
</table>

> **Proprietary software.** Copyright (c) 2026 Aniket Banerjee. All rights reserved.
> You may not use, copy, modify, distribute, or create derivative works from this
> project without prior written permission. See [LICENSE](LICENSE.md) for details.
> Contributions and redistribution are not accepted.

---

<a name="features"></a>
## ✨ Features

### Highlights

| | | |
|:--|:--|:--|
| 🖥️ **Native GUI**<br><sub>Small egui binary with dark/light themes</sub> | 📦 **Parallel instances**<br><sub>Run several at once, each with its own console</sub> | 🧩 **Modrinth built in**<br><sub>Mods, packs, shaders and more, installed in a click</sub> |
| 🗂️ **One version list**<br><sub>Local and Mojang versions merged, with filters</sub> | 🔐 **Solid accounts**<br><sub>Offline, Ely.by and Microsoft, Argon2id-hashed</sub> | ☕ **Smart Java**<br><sub>Right runtime picked automatically, JVM presets included</sub> |

<details>
<summary><b>Show the full feature list</b></summary>

<br>

- 🖥️ **GUI** (eframe/egui): General, Console, Instances, Versions, Servers,
  Accounts, Skins, Modrinth, News, Settings and Diagnostics tabs, with
  dark/light theme and Material-style icons.
- 📦 **Instances**: named game directories. Create or delete instances (deleting
  never touches the game files), select one on the General tab and launch.
  Several instances can run at the same time, each with its own console,
  Stop and Kill.
- 🚀 **Launch pipeline**: version discovery in three directory layouts, offline
  accounts (vanilla-compatible `OfflinePlayer:<name>` UUIDs), classpath
  assembly with dedup and LWJGL-conflict resolution, natives extraction,
  unsafe JVM-arg filtering and Java major-version selection. Memory is set
  via JVM flags (`-Xms`/`-Xmx`); the launcher refuses to start the game
  without heap flags or without a game directory.
- 🗂️ **Versions tab**: one merged list of versions auto-discovered in the active
  instance's directory (vanilla, Fabric, any modded install) and every
  version from the Mojang manifest. Includes type/loader filters, sorting,
  search, and Select/Install buttons per row.
- 🧩 **Modrinth tab**: search mods, resource packs, data packs, shaders,
  modpacks, plugins and server software. Filter by MC version, loader,
  category and license. Project pages show descriptions, changelogs, version
  lists and R/B/A release badges. Downloads go to the instance (mods,
  resource packs) or the Downloads folder (data packs, shaders, plugins,
  servers).
- 🔐 **Accounts**: Offline (Argon2id-hashed password in the launcher DB),
  Ely.by and Mojang/Microsoft (device-code flow). Removal re-authenticates.
- 🌐 **Servers**: import/export Minecraft's `servers.dat` without losing
  per-server icons. The NBT merge keeps every tag it doesn't touch. Also
  includes a TCP status probe.
- 🎨 **Skins**: download from Crafatar by nickname, import local 64x32/64x64
  PNGs, and preview in-app.
- 👤 **Profiles**: named settings snapshots (JSON); create, switch and delete.
- 🩺 **Diagnostics**: DNS, HTTP and TCP checks against Mojang services and game
  servers.
- 🔔 **Notifications**: bottom-left toast stack with a countdown bar. Error
  toasts carry the error code and the log tail; click to expand.
- 📝 **Logs**: numbered session logs (`logs/game-N.log` per launch,
  `logs/launcher-N.log` for the launcher itself).
- ☕ **JVM presets**: Minimal (`-Xms1m -Xmx4g`), optimized G1GC, Shenandoah, ZGC
  and Parallel GC sets, plus free-form editing with live validation. Java is
  auto-detected by default or pinned to a custom executable (a checkbox
  switches between the two modes).
- ⌨️ **CLI**: `versions`, `install` and `launch` subcommands for scripting
  (`launch` requires an explicit `--game-dir`).

</details>

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="status"></a>
## 🗺️ Status

Zyro Client is in **private development**. There are no public downloads yet.

| Stage | Who gets it | State |
|:--|:--|:--|
| 🧪 Internal testing | Developers only | <img src="https://img.shields.io/badge/Current-00C9F2?labelColor=03050D" alt="Current"> |
| 🅰️ Alpha | A small, hand-picked group | <img src="https://img.shields.io/badge/Planned-A8AFBE?labelColor=03050D" alt="Planned"> |
| 🅱️ Beta | A limited group | <img src="https://img.shields.io/badge/Planned-A8AFBE?labelColor=03050D" alt="Planned"> |
| 🎉 Release | Everyone | <img src="https://img.shields.io/badge/Planned-A8AFBE?labelColor=03050D" alt="Planned"> |

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="build"></a>
## 🔨 Build

```sh
cargo build --release
```

The binary lands in `target/release/zyro-client`.

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="usage"></a>
## 🚀 Usage

Run without arguments to open the GUI:

```sh
zyro-client
```

<details>
<summary><b>Command-line reference</b></summary>

<br>

List installed Minecraft versions:

```sh
zyro-client versions [--game-dir <dir>]
```

Install a vanilla version or a supported mod loader:

```sh
zyro-client install --mc <version> --loader <vanilla|fabric|quilt|neoforge|forge> --game-dir <dir>
```

Launch an installed version with an offline username:

```sh
zyro-client launch --version <name> --game-dir <dir> --username <nick> [--ram <size>] [--server <host[:port]>] [--dry-run]
```

</details>

Launcher settings, accounts, servers, profiles, skins, instances and logs are
stored in the application data directory. Existing installations keep their
current data locations during development; a managed migration is planned
before the alpha release.

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="under-the-hood"></a>
## ⚙️ Under the hood

| Area             | How Zyro Client does it                              |
|:-----------------|:-----------------------------------------------------|
| Interface        | egui GUI in a small native binary                    |
| Storage          | typed JSON files (config, accounts, ...)             |
| Version JSON     | serde struct parsing, full install with SHA-1 checks |
| Version list     | one merged local + remote catalog                    |
| servers.dat      | NBT-preserving merge, icons survive                  |
| CLI              | waits as long as the game runs                       |
| Java runtime     | required major version auto-selected                 |
| Instances        | multiple instances, parallel launches                |
| Mods             | Modrinth search, pages and installs                  |
| Offline accounts | vanilla-compatible UUIDs, Argon2id password DB       |

<details>
<summary><b>Source layout</b></summary>

<br>

```text
src/
├── main.rs               — entry point: CLI dispatch, GUI bootstrap
├── cli.rs                — clap definitions for the scripting subcommands
├── game/                 — the launch pipeline
│   ├── launcher.rs       — launch plan construction
│   ├── classpath.rs      — classpath assembly with dedup
│   ├── jvm.rs            — JVM flag presets and validation
│   ├── instances.rs      — instance registry (instances.json)
│   ├── version.rs        — local version discovery
│   ├── version_json.rs   — version JSON → launch plan inputs
│   └── java/
│       ├── locator.rs    — JDK/JRE discovery
│       └── download.rs   — Temurin/Zulu/Corretto runtime downloads
├── account/              — mod.rs re-exports the everyday API
│   ├── auth.rs           — offline, Ely.by and Microsoft authentication
│   ├── store.rs          — account store (Offline / Ely.by / Mojang)
│   └── db.rs             — Argon2id password DB for offline accounts
├── updater/              — remote discovery and installation
│   ├── mod.rs            — Mojang manifest, SHA-1 + download helpers
│   ├── loaders.rs        — Fabric/Quilt/NeoForge/Forge build discovery
│   ├── vanilla.rs        — vanilla version install (client jar + assets)
│   ├── loader_install.rs — mod loader installation
│   └── libraries.rs      — Maven library resolution shared by installers
├── content/              — mod platform
│   ├── mod.rs            — Modrinth API client and downloads
│   └── modpack.rs        — .mrpack modpack installation
├── services/             — launcher feature services
│   ├── settings.rs       — typed settings (config.json)
│   ├── servers.rs        — servers.dat NBT merge + status probe
│   ├── news.rs           — news feed
│   ├── skins.rs          — skin download/import/preview
│   ├── diagnostics.rs    — DNS/HTTP/TCP checks
│   └── notifications.rs  — toast model (aging, countdown, expand)
├── util/                 — shared infrastructure
│   ├── home.rs           — launcher home layout (portable)
│   ├── logs.rs           — session logs
│   ├── nbt.rs            — NBT read/write for servers.dat
│   └── net.rs            — HTTP agent
├── lang/                 — UI translations (ru, de, es, fr, ...)
└── gui/                  — the eframe/egui interface
    ├── mod.rs            — module docs and wiring
    ├── state.rs          — App state, shared types, version model
    ├── app.rs            — frame loop, navigation, confirmation dialogs
    ├── screens/          — one file per screen: general, instances,
    │                       versions, servers, accounts, skins, news,
    │                       settings, diagnostics
    ├── freestanding/     — App logic by concern: game (launch/stop/kill),
    │                       console, java, modpack, persistence, toasts,
    │                       visuals
    ├── theme/            — fonts.rs (CJK fallback), icons.rs (Material Icons)
    ├── content_ui.rs     — the Modrinth browser
    ├── toast_ui.rs       — notification rendering and painter icons
    └── tests.rs          — GUI unit tests
```

</details>

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="faq"></a>
## ❓ FAQ

<details>
<summary><b>Can I download Zyro Client?</b></summary>

<br>

Not yet. It is in private development, and public builds will come through the
release stages listed under [Status](#status).

</details>

<details>
<summary><b>Is it open source?</b></summary>

<br>

No. Zyro Client is proprietary. See [LICENSE](LICENSE.md) for the exact terms.

</details>

<details>
<summary><b>Can I contribute or reuse the code?</b></summary>

<br>

No. Contributions and redistribution are not accepted without prior written
permission. You can ask using the contact address below.

</details>

<details>
<summary><b>I found a bug or a security problem. What do I do?</b></summary>

<br>

For vulnerabilities, follow [SECURITY.md](SECURITY.md). For anything else, see
[SUPPORT.md](SUPPORT.md).

</details>

<details>
<summary><b>What changed between versions?</b></summary>

<br>

See [CHANGELOG.md](CHANGELOG.md).

</details>

<p align="right"><a href="#top">⬆ back to top</a></p>

---

<a name="contact"></a>
## 📬 Contact

🌐 Website: [zyro-client.pages.dev](https://zyro-client.pages.dev)

For permission or licensing requests: **contact_aniket.banerjee@proton.me**

<br>

<p align="center">
  <img src="https://zyro-client.pages.dev/assets/brand/mark-z-transparent.png" width="48" alt="Zyro Client mark"><br>
  <sub>© 2026 Aniket Banerjee. All rights reserved.</sub>
</p>
