# THUnet

**English** | [简体中文](README.zh-CN.md)

A small cross-platform app that logs you into the Tsinghua University campus network (`auth.tsinghua.edu.cn`, SRun3K portal) and keeps the connection alive. On the desktop it lives in the tray; on Android it is a plain APK. IPv4 and IPv6 work alike, including the IPv6-only `Tsinghua-IPv6` Wi-Fi.

One executable, no runtime dependencies, no console window; runs on Windows, Linux, macOS and Android, and speaks Chinese or English.

> **New here?** Read [Quick start](#1-quick-start) — you only need your TUNET account name and password. The protocol details are at the very end of this document; you never need them to use the app.

## Contents

**Getting started**

1. [Quick start](#1-quick-start)
2. [The window at a glance](#2-the-window-at-a-glance)
3. [Everyday tasks](#3-everyday-tasks)
4. [Troubleshooting](#4-troubleshooting)
5. [Command line](#5-command-line)

**Android**

- [Android](#android)

**Reference**

6. [Where your data lives](#6-where-your-data-lives)
7. [Installing, uninstalling, shortcuts](#7-installing-uninstalling-shortcuts)
8. [Installing with winget](#8-installing-with-winget)

**For the curious / for developers**

9. [How the network login actually works](#9-how-the-network-login-actually-works)
10. [Building from source](#10-building-from-source)
11. [Project layout](#11-project-layout)
12. [Limits and notes](#12-limits-and-notes)
13. [Shared machines: the multi-user design](#13-shared-machines-the-multi-user-design)
14. [License](#14-license)

---

## 1. Quick start

1. **Get the executable.** Take the installer for your system (recommended), or build it yourself (see [Building from source](#10-building-from-source)):

   | System | File | Install with |
   | --- | --- | --- |
   | Windows | `thunet-<version>-x64.msi` | double-click, `msiexec /i thunet-<version>-x64.msi` (administrator rights, installs to `Program Files`; one or two elevation prompts, see [§7](#7-installing-uninstalling-shortcuts)), or `winget install --id THUnet.THUnet -e` once published (see [Installing with winget](#8-installing-with-winget)) |
   | Debian / Ubuntu (x86-64) | `thunet_<version>-1_amd64.deb` | `sudo apt install ./thunet_<version>-1_amd64.deb` |
   | Debian / Ubuntu (arm64) | `thunet_<version>-1_arm64.deb` | `sudo apt install ./thunet_<version>-1_arm64.deb` |
   | Arch Linux (x86-64) | `thunet-<version>-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./thunet-<version>-1-x86_64.pkg.tar.zst` |
   | Arch Linux (aarch64) | `thunet-<version>-1-aarch64.pkg.tar.zst` | `sudo pacman -U ./thunet-<version>-1-aarch64.pkg.tar.zst` |
   | Fedora (x86-64) | `thunet-<version>-1.x86_64.rpm` | `sudo dnf install ./thunet-<version>-1.x86_64.rpm` |
   | Fedora (aarch64) | `thunet-<version>-1.aarch64.rpm` | `sudo dnf install ./thunet-<version>-1.aarch64.rpm` |
   | other Linux (x86-64) | `thunet-<version>-linux-x64.tar.gz` | unpack and run `./thunet` (optionally `./thunet shortcut` for a desktop launcher) |
   | other Linux (arm64) | `thunet-<version>-linux-arm64.tar.gz` | unpack and run `./thunet` (optionally `./thunet shortcut` for a desktop launcher) |
   | Android 13+ (arm64) | `thunet-<version>-arm64.apk` | download it on the phone and tap it (sideloading; see [Android](#android)) |

2. **Run it.** Start `THUnet` from the Start Menu / application menu, or run `thunet` in a terminal. A small window opens; everything the app does is written to the log strip at the bottom of that window.
3. **Open Settings.** Click the gear in the top-right corner of the window.
4. **Enter your credentials.** Type your TUNET account (for example `1234567890`) and your password, tick **Remember password**, then click **Apply**. The password is sealed with a random per-install key before it touches the disk, and never ends up in the settings file. The core owns that key and the sealed blob; the window never reads them back.
5. **Connect.** Go back to the Status page and click **Connect** (or just wait a few seconds if *Connect on startup* is already enabled). The dot in the header turns green and your IPv4 address appears.

That is all. From now on the app reconnects by itself whenever the network comes back, and closing the window only hides it in the tray.

**Optional, worth doing once:**

- Settings → **Start with the system**, so the client is already running after a reboot.
- Settings → **Start minimised to tray**, if you do not want the window to pop up at login.
- Settings → **Language**, to pick 中文 or English instead of following the system language.

## 2. The window at a glance

The window has exactly two pages, switched with the gear in the top-right corner; the arrow in the same place on the settings page leads back. It opens in the middle of the monitor, and a fixed size means each launch starts from the same place.

| Light | Dark |
| --- | --- |
| <img src="docs/images/en-status-light.png" width="400" alt="The THUnet status page in the light skin"> | <img src="docs/images/en-status.png" width="400" alt="The THUnet status page"> |

*The status page, in the light and the dark skin.*

### Status page

| Element | Meaning |
| --- | --- |
| Coloured dot + label | Whether the link reaches the internet: `Online`, `Offline`, or `Unknown` while no core answers. The hover text spells out, in one sentence, what stands behind that word — `Signed in on the campus network: the portal reports a session for this address`, `Not signed in on the campus network: the portal answers, but no session exists for this address` — and the other cases the same way: an OS-owned 802.1X session, no link at all, a link nothing answers on, another network's portal page, and the two online cases (no login needed, not the campus network) |
| `Account` | The account the portal reports for the current session. A `-` stands there while the account has no session. The superscript count beside it is the number of devices the account has online across the campus network; clicking it opens the *Online devices* list, one row per device, with an icon per device and a dot on the machine the window runs on. The whole portal block is blanked as soon as the link changes, so the previous link's account, service and traffic are never shown under the new interface |
| `Link` | Which interface carries the default route: `Ethernet` / `WLAN` / `Mobile data` (Android cellular) / `USB tethering` (a phone sharing its connection over USB), or `-` when there is no route at all, which is the same placeholder the rest of the column uses for a value that does not exist. Beside it, the campus service the session belongs to rides as a quiet tag (a dimmer shade than the link kind) whenever the portal names one: `Tsinghua-Secure` (802.1X, owned by the OS), `Tsinghua-IPv4`, `Tsinghua-IPv6`, `Tsinghua`, or the access policy of a wired link (`PermitALL`). Deployment suffixes such as `tsinghua-secure_new` are dropped so a rename does not look like a new service, and the raw value is on hover. With a cable and Wi-Fi both up the link kind is the one the OS actually routes on — the first thing to look at when a session appears to come and go |
| `IPv4` / `IPv6` | The address this machine holds on the network it is using, each with a **Copy** button: the one the portal reports while a session is up, otherwise the local address of the current link (mobile data, another Wi-Fi, or a campus link still waiting for a login). `-` when there is no link at all. The IPv6 half only ever shows an address this machine itself holds (a link-local `fe80::` one is not one) and never the portal's word, which is IPv4-only: an empty cell means the operating system has no IPv6 address on that link even when the `Link` line says `v4+v6`, because families there are counted from the route the kernel has. The common cause is a Linux connection configured to ignore IPv6 — see [The IPv6 row is empty](#the-ipv6-row-is-empty) |
| `Session traffic` | Bytes downloaded / uploaded during this session, as `↓ 1.2 GB` / `↑ 3.4 MB`. While the portal reports no session for this address the numbers are unknown and both counters read `↓ - B` / `↑ - B`: the arrows and the unit stay, so the row keeps its shape and never claims a session that has moved nothing |
| `Service` | Whether a core is answering, with its version and uptime; it turns to `not running` as soon as the core is stopped. The button beside it stops or starts that process — like `thunet service stop`, it never closes the window. In a portable setup the row is called `Core` and the button works the same way: its core is a thread of the tray host, so Stop ends that thread and Start asks the tray host to run it again |
| **Connect** / **Disconnect** / **Refresh** | Manual actions; only the ones that make sense are enabled |
| Log strip | The most recent events, newest at the bottom |

Log lines look like this:

```
[2026-10-20 12:56:26] [INFO] connected
[2026-10-20 12:56:41] [DEBUG] portal: auth.tsinghua.edu.cn
```

Each level (`DEBUG`, `INFO`, `WARN`, `ERROR`, `FATAL`) has its own colour. Log text is always English — it is developer-facing diagnostics, so it does not follow the *Language* setting; everything else in the window does. The strip shows the newest lines and scrolls.

No log line carries an address or the portal's own answer: a log is what gets pasted into a bug report, and the machine's address is the one thing there that identifies it. `thunet status` is where the addresses are, and it prints them only when asked.

*Settings → Log level* hides lines below the chosen level (`DEBUG` shows everything, then `INFO`, `WARN`, `ERROR`). Hiding is display-only: the lines are still kept, so lowering the level again brings them back.

Right-click on selected log text copies the selection straight to the clipboard. With nothing selected, right-click opens a small menu with **Copy line** and **Copy all** (both copy only what the current level shows). Holding the left button on a row for 450 ms opens the same menu, and adds a range: hold a second row while it is open and it offers **Copy selected lines** for everything between the two. A tap anywhere else closes the menu and clears the pick.

### Settings page

| Light | Dark |
| --- | --- |
| <img src="docs/images/en-settings-light.png" width="400" alt="The THUnet settings page in the light skin"> | <img src="docs/images/en-settings.png" width="400" alt="The THUnet settings page"> |

*The settings page, in the light and the dark skin.*

| Setting | Effect |
| --- | --- |
| Start with the system | Three modes on one row: Off / Service only / Service and tray (see [7](#7-install-uninstall-shortcut)). "Tray only" is not offered — the tray never starts a core by itself, so the icon would only ever report "service not running". On both platforms this row needs administrator rights: registering or changing the service, and starting or stopping it. The tray part alone is per user and needs no elevation once the service is already enabled |
| Start minimised to tray | On the same row as *Connect on startup* and *Stay online*, and independent of the autostart row above: autostart can stay hidden while a manual launch opens the window, or the other way round. Greyed out in *Service only*, where no tray starts |
| Connect on startup | Log in as soon as a usable network appears. It seeds the core's runtime intent at start and nothing else: a session that drops later is *Stay online*'s business |
| Stay online | Sign back in after the session is lost behind your back (a kick, a timeout, a logout on the portal website), until you press **Disconnect**. Off means a dropped session stays dropped, and the startup attempt is bounded: it keeps retrying for five minutes of usable link time, then stops with a log line |
| Create desktop shortcut | Puts a launcher for the running executable on your desktop (the same action as `thunet shortcut`) |
| Account / Password / Remember password / Apply / Revert | This is the only row that does not save as you type: the button turns into the accent colour and an *Unsaved* marker appears while it differs from what is stored. Applying seals the password into `credential.bin` (never into the JSON file) and passes it to the running session immediately; if the service is down, Apply asks to start it first (administrator) and sends the credential once it answers. The window keeps no copy afterwards: the field goes blank and its placeholder says the saved value is kept, and re-typing the stored password is compared against the core (`CheckCredentials`) so it does not look unsaved. *Revert* drops the edits and restores the stored account, password and checkbox (it is greyed out while *Remember password* is off, since there is nothing stored to go back to) |
| Language | Follow system (default), 中文, English |
| Skin | Follow system (default), Light, Dark. Applied to the window immediately, and remembered in `config.json`, so the next launch starts in the same skin |
| Log level | `DEBUG` / `INFO` / `WARN` / `ERROR`: the lowest level shown in the log page (`INFO` by default, stored in `config.json`) |
| Version | Version on the left, build time on the right (local clock to the second, with its UTC offset); the prefix says whether the binary is a `Release` or `Debug` build, so a local test package is never mistaken for a release one; the GitHub icon next to the version opens this repository |

The three switches confirm the state they just moved to in a toast (*Start with system: On*), because nothing else on the page changes when one of them is flipped.

**Connect** uses the password the background worker holds: at launch that is what the credential file has (only if *Remember password* was saved), and afterwards whatever was last applied — text typed into the fields does nothing until **Apply**, which is what the *Unsaved* marker warns about. Because the core owns the secret, the window never shows it back: at launch the field is empty with a *Saved — leave blank to keep it* hint, and *Remember password* reflects whether the core will load it again. Unticking *Remember password* and applying deletes the stored entry without logging out — the password the core already holds keeps working until the process exits. With no password anywhere, **Connect** reports it instead of sending an empty login to the portal.

**Applying while online replaces the session.** The portal keeps one session per address and proves a password only by accepting a login, so the core logs out, signs in with the new pair and — if the portal refuses it — signs the previous account straight back in. Nothing is written to `credential.bin` until the new pair has worked, which is what keeps the machine reachable when a typed password is wrong; the connection drops for about a second either way. When the core holds no credential to fall back on, Apply asks first, because a wrong password would leave the machine offline with nothing to sign back in with. With *Remember password* ticked both fields are required — a renamed account never inherits the old password — so Apply stays disabled until the password is retyped.

Having no saved password is not the same as being offline: the client keeps asking the portal for the session state either way, so an existing session (today's, or one another device on this network created) still shows up as online with its account, addresses and traffic.

The build stamp shows the version on the left and, on the right, the local time of the compile that produced this binary with its UTC offset (`Built at 2026-10-20 19:23:23 +08:00`). Both are embedded at build time (`build.rs`), so the stamp always matches the running executable — handy when you are not sure whether the update actually took. The wall clock is rendered in the timezone of whoever is looking, so the same binary reads differently on a machine set to another zone; the offset says which one you are seeing.

**Connect is greyed out off-campus.** A login can only succeed behind the campus portal, so the client works out what the link allows — it probes when something changes (a new address, a new interface, a new route to the portal, a click), not on a timer — and disables the button, with the reason on hover, when the machine is on an 802.1X network such as `Tsinghua-Secure`, has no link at all, sits behind someone else's captive portal, or already reaches the internet without a portal. The same reason sits in an amber band at the top of the Status page, so it stays readable without hovering; the band is a warning rather than an error and goes away by itself once a probe sees a campus portal again. The same reason sits in an amber band at the top of the Status page, so it stays readable without hovering; the band is a warning rather than an error and goes away by itself once the probe sees a campus portal again. The same amber band reports *Connect on startup is on, but no account or password is saved* — and, while a leftover portal session is still up, that it will not reconnect on its own. A configuration gap rather than a failure, which is why it is not red. A band that does not fit is cut after three lines with an ellipsis, and hovering it shows the whole text. **Refresh** stays available in every case, and **Disconnect** works both while a session is up and while the core still wants to be online (retrying, or waiting for a link), so it is also how automatic reconnection is called off.

### Tray icon

**Left-click the tray icon** to show the window (or to bring an existing one back to the front); **double-click** it to hide the window again. Telling the two apart takes a fixed 300 ms, so a single click acts once that delay has passed. **Windows only**: the Linux tray is an AppIndicator, which reports no clicks and has no tooltip, so use `Show window` / `Hide window` in its menu there and read the state from the window.

A portable setup is marked as such in the taskbar and the tray: the window icon is blue instead of green, the tray icon moves the whole green/amber/grey scale into blue (online blue, authenticating light blue, offline dark blue), the title bar and Alt-Tab entry read `THUnet Portable`, and so does the tray tooltip. The white letter stays the brand **T** in both modes — a second glyph only made the 16 px tray icon unreadable.

**Right-click** for `Show window`, `Hide window`, `Connect`, `Disconnect` and `Quit`.

Closing the window only ends the window process — the tray icon stays and the app keeps working; `Show window` starts a fresh window, which opens on the Status page with the log filled from the core's history. `Quit` ends the tray host, its icon and its window: the background service keeps running, whatever the autostart mode says, and is stopped explicitly from the status page's *Stop* button or with `thunet service stop`. A portable setup has no service to outlive it — the core is a thread of the tray host — so `Quit` ends both.

### Feedback messages

Every action answers with a coloured strip at the bottom of the window: **green** for success, **red** for failure, **blue** for information such as "already online", "copied", or the state a switch just moved to ("Start with system: On"). Nothing succeeds silently.

## Android

THUnet runs on Android too: the same program, the same two pages, the same account. It is a normal APK rather than a store app, so you install it yourself — *sideloading* — and Android asks once to allow installs from the browser or file manager you used.

| Status page | Settings |
| --- | --- |
| <img src="docs/images/en-android-status.png" width="250" alt="The THUnet status page on Android, with the account and the addresses hidden"> | <img src="docs/images/en-android-settings.png" width="250" alt="The THUnet settings page on Android"> |

*The Android app with **Hide private info** on, so the account and the addresses are shown as dots.*

### Installing

1. Download `thunet-<version>-arm64.apk` on the phone (Android 13 or newer, arm64 devices) and tap it.
2. Let the browser or file manager install apps when Android asks, then tap **Install**.
3. Open THUnet, tap the gear, enter your TUNET account and password, tick **Remember password** and tap **Apply**.
4. Back on the status page, tap **Connect** — or leave **Connect on startup** on and the next launch does it for you.

The system back gesture is the arrow in the corner: it closes an open menu, the device list or a question first, then leaves the settings page for the status page, and only then sends the app to the background.

### How much stays behind

The **Background** row is the phone's version of the desktop's autostart row, in the same order:

| Level | What it means |
| --- | --- |
| Off | Nothing stays behind. Swiping the app away ends the session; opening it again is the only way back. |
| Wi-Fi change | Android wakes the app when Wi-Fi changes and signs in, with no notification. A 15-minute background job covers the rest. |
| Resident | A foreground service with a silent notification: the session survives a swipe from recents and also starts at boot. Android asks for the notification permission the first time. |

**Stay online** is a different switch and keeps its desktop meaning: whether the core signs back in after the session drops, independent of anything staying behind.

Under *Wi-Fi change* and *Resident* sits one more row, **Allow background wake-up**. By default the system limits the app's background power *and blocks its background network*: while that is in effect not even a name resolves, so a wake-up cannot sign in and the app looks offline even though the link is fine. **Open settings** shows the system's battery dialog first and then continues to the app's info page, where the vendor keeps its autostart and power-policy toggles; the app cannot read those two, so a tick box records your confirmation. The status line reports the battery restriction exactly as the system does.

### Worth knowing

- **Notifications.** Only *Resident* shows one; it is silent, low-priority, and its buttons disconnect or return to *Wi-Fi change*. Login failures stay in the log, never in the shade.
- **802.1X sessions.** No switch and no permission: the portal names the service that opened a session in its `domain` field (`tsinghua-secure_new` for the OS-level 802.1X login), and that is what tells a session the app must not touch from one it owns.
- **Password managers.** The account and password fields are drawn by the app, but they are registered with Android's autofill support, so Bitwarden and others offer to fill them and to save a new pair.
- **Battery savers.** Some vendors (MIUI, EMUI, ColorOS …) stop background apps aggressively, and by default also cut their background network. *Wi-Fi change* and *Resident* only work once the battery restriction is lifted from the row above and autostart is allowed; *Force stop* always wins until you open the app again.
- **Launcher shortcuts.** Long-press the THUnet icon on the home screen to pick **Connect** or **Disconnect** without opening the window: a toast reports the outcome, and the request is served even when the app is not running.
- **Updates.** Download the new APK and tap it over the old one: settings and the saved password are kept, as long as the signing key is the same. A debug build and a release build use different keys, so switching between them means uninstalling first.
- **One file per phone.** Releases are `arm64-v8a` only; older 32-bit phones cannot install them.

## 3. Everyday tasks

**Start the service** — the window never starts it by itself: while the `Service` row says `not running`, click **Start** next to it (or run `thunet service start`). On Windows, if the service is not registered yet, **Start** registers it first (one administrator prompt) and then asks the SCM to start it; it never falls back to a user-run process. A red banner at the top of the Status page says the same until a service answers again. **Stop** ends the machine service and leaves the window open.

The one exception is a portable setup (`--state-dir` / `THUNET_STATE_DIR`), where both platforms behave identically and there is no machine service: the core is a thread of the tray host unless you start one of its own. The status page's `Core` row starts and stops it either way; `thunet service start|stop|restart` does the same from a terminal (a core process of that state directory, which the host and an open window attach to), and `service enable|disable|status` control the app's own login entry. Only `install`/`uninstall` are refused — `thunet --machine service …` is the way to the machine service. Naming a portable setup means naming its directory: a bare `thunet` is machine mode.

**Log in and out** — use the buttons on the Status page, the tray menu, or `thunet login` / `thunet logout`. If a session already exists the client says so instead of authenticating twice.

**See your address** — the IPv4/IPv6 rows refresh automatically every 15 seconds while online. Click **Copy** and a confirmation strip appears.

**Keep it running without a window** — close the window. The tray icon stays, logging continues, and the session is kept alive with a request to the campus homepage every 5 minutes.

**Start with the computer** — Settings → *Start with the system*. Enable *Start minimised to tray* as well if the window should stay hidden (the autostart entry then carries `--minimized`). On both platforms the service half asks for administrator rights once: the background core is a machine-wide service, not a per-user process. The tray half is per user.

**Switch language** — Settings → *Language*. The choice is stored in the config file and applies immediately.

## 4. Troubleshooting

| Symptom | What to do |
| --- | --- |
| Log says `login rejected` / `E2901` | Wrong password. Re-enter it in Settings, tick *Remember password* again and click **Apply**. |
| Log says `E2808 Control policy not found` | The portal reported an unexpected access-controller id. The client normally detects it automatically; on a captive Wi-Fi it can only guess. Reconnect to the campus Wi-Fi and click **Refresh**. |
| Log says `E2553` | The account is already online elsewhere (phone, another laptop). Log out there first. |
| Internet works but no session appears | You are on `Tsinghua-Secure` or another 802.1X network, where no portal login is needed — the client stays idle by design. |
| Nothing happens after clicking **Connect** | Read the log strip. When the machine has no link at all, the client waits 30 s before retrying. |
| The status band says the service runs an older build | The window and the service came from different builds: an install replaced the binary while the old service kept running. Click **Restart** in the `Service` row (one administrator prompt), or run `thunet service restart`. |
| **Connect** is greyed out | The client does not think a login can work here (802.1X Wi-Fi such as `Tsinghua-Secure`, no link, another operator's portal, or the internet already works). Hover the button for the exact reason; **Refresh** still polls the portal. |
| **Connect** says `No account or password saved` | Nothing is available to log in with: type the password in Settings and click **Apply**. The client does not send an empty login to the portal. |
| The log says `the new credentials were not accepted` | An account switch was refused by the portal. The previous account is signed back in automatically and the stored credential was not touched, so the machine stays online; re-enter the password and apply again, or click **Revert** to drop the edit. |
| The window disappeared | It is in the tray. Click the tray icon (or use `Show window` in its menu). |
| The app crashed | Read `crash.log` next to `config.json` (see [Where your data lives](#6-where-your-data-lives)). The app has no console, so that file is the only record. |
| A command prints nothing in PowerShell | The binary has no console and PowerShell does not wait for it. Use `cmd /c thunet status` or `Start-Process -Wait thunet`. |

### The IPv6 row is empty

`IPv6` prints the address this machine would use as a source for the internet, so an empty cell means the operating system holds no usable global address on that link: `fe80::` does not count, and the portal never contributes one because `rad_user_info` only knows IPv4. The `Link` line above can still say `v4+v6` — families are counted from the route the kernel has, and a router advertisement installs a default route whether or not it hands out an address.

Two machines on the same cable can disagree. Windows asks for an address over DHCPv6 out of the box; an Ubuntu install provisioned by cloud-init commonly ends up with a `/etc/netplan/50-cloud-init.yaml` that carries `dhcp4: true` only, and netplan then writes `ipv6.method: ignore` into the NetworkManager connection — it takes the router's default route and asks for no address.

Check which of the two this machine is:

```bash
ip -6 addr show dev enp0s31f6
nmcli -g ipv6.method,ipv6.addr-gen-mode con show netplan-enp0s31f6
```

`ignore` is the answer. Ask for an address with a second netplan file: netplan merges the files in name order and the later one wins for the keys it sets, so the cloud-init file stays untouched.

```bash
sudo vim /etc/netplan/60-ipv6.yaml
```

```yaml
network:
  version: 2
  ethernets:
    enp0s31f6:
      dhcp4: true
      dhcp6: true
      accept-ra: true
```

```bash
sudo chmod 600 /etc/netplan/60-ipv6.yaml
sudo netplan try
```

`netplan try` reverts on its own after two minutes unless the configuration is accepted, which is what makes it safe to run over ssh on the link being reconfigured. Once `ip -6 addr` shows an address, the row fills in on the next status poll; **Refresh** asks now instead of waiting.

Nothing here is campus-specific: a link with no global IPv6 address shows an empty cell, and the session does not depend on it either way.

## 5. Command line

The window is the default mode; every subcommand is optional, and the same executable does both jobs.

```
thunet                       # tray host + window (same as no arguments)
thunet --minimized           # start the tray host without a window
thunet core                  # background service: owns the network session
thunet service <action>      # install/uninstall/enable/disable/start/stop/restart/status
thunet quit                  # ask the running app to exit and wait until it is gone
thunet status                # JSON: service state + portal session/traffic
thunet login                 # authenticate: stdin three lines, -i to ask, --cmd/--bash for the line
thunet logout                # ask the service to de-authenticate
thunet ac-id                 # portal ac_id the service is using
thunet config                # the core's effective settings; --auto-connect/--keep-online/--remember-password on|off
thunet shortcut              # create a desktop shortcut
thunet completions <shell>   # print a bash/zsh/fish/elvish/powershell completion script
thunet selftest              # note: the real test vectors live in `cargo test`
```

On Windows the MSI puts the executable in `C:\Program Files\THUnet\bin` and appends that directory to the system `PATH`, so `thunet` works in any shell started after the install; the `.deb`, the pacman package and the RPM package install it as `/usr/bin/thunet`.

`thunet config` asks the running core for its effective settings — the portal host, `ac_id`, the account, `has_password`, `remember_password`, `auto_connect` and `keep_online` — and prints the path of the file that holds the rest (`core.json`; `https`, `ip` and the reconnect delay have no UI or switch). It does not read the window's file at all. `--auto-connect on|off`, `--keep-online on|off` and `--remember-password on|off` (alias `--remember-pwd`) are the CLI form of the three switches on the Settings page: they go to the core, which is the process that acts on them and the only one that may write them down. `--remember-password off` deletes the sealed copy the core holds, exactly like unticking *Remember password*, and the answer is the core's own `CredentialState`, so the service has to be running.

Completion scripts come from the same `clap` definition the parser uses, so they cover every subcommand (including `service <action>`) and every global flag:

```
thunet completions bash > ~/.local/share/bash-completion/completions/thunet
thunet completions zsh  > ~/.zfunc/_thunet        # with: fpath=(~/.zfunc $fpath)
thunet completions fish > ~/.config/fish/completions/thunet.fish
```

The `.deb`, the pacman package and the RPM package already install bash, zsh and fish completions under `/usr/share`, so they work right after `apt install` on Debian/Ubuntu, `pacman -U` on Arch and `dnf install` on Fedora with nothing to set up.

The tray host is the desktop frontend that stays running: it owns the tray icon, the single-instance guard and the core link, and it starts the window process on demand, so nothing of the GPU driver or the font stack stays resident while the window is closed. The window is only a *frontend*. The network session lives in `thunet core`, which the frontend talks to over a machine-wide local socket (a named pipe on Windows, an abstract Unix socket on Linux). The frontend never starts that process on its own: it comes from autostart, `thunet service start`, or the *Start* button on the status page. Closing the window therefore keeps you online, and the core is the half that can start at boot — a systemd **system** unit on Linux, a **Windows service** on Windows, both registered by the *Start with the system* setting. Registering, starting and stopping the service needs administrator rights on both platforms.

`status`, `login`, `logout` and `ac-id` are frontends too: they ask the running service over that same socket instead of contacting the portal themselves, so there is exactly one owner of the session. With no service running they stop with an error naming the command that starts it — they never fall back to a second, unmanaged connection.

`thunet login` gets the account and the password one of two ways: three lines on stdin (nothing is asked), or `-i`, which asks on the console. Without either it just connects with the pair the service already holds. The pair is never taken from an argument, and the report is the same in all three cases — it starts with where the account came from: `account: alice (stored)`, `account: alice (stdin, remember yes)` or `account: alice (asked)`.

The three lines are, with what an empty one means:

1. the account — empty keeps the account the service already holds;
2. the password — empty keeps the password the service already holds;
3. remembering — stored by default. Only an explicit `n`, `no`, `0` or `false` skips it, and skipping also deletes a password stored earlier: the same clear the window does when you untick *Remember password*.

The default on line 3 is "store" on purpose: saving the password is what most people want, and while the machine is online the core proves a pair before it writes it, falling back to the credential it already had when the portal refuses it. Offline there is nothing to prove it against, so the pair is stored first and used when the network returns.

Without `-i` nothing is asked on any platform: on Windows the executable is a windowed binary, so it owns no console of its own, and the console it attaches to is one the shell is reading at the same time — an Enter would be taken by the shell's own line editor and the answers split between the two. That is why the default path is a pipe, and why `-i` is your explicit promise that a shell is waiting to answer.

`-i` asks those three things instead of reading them — the account (the stored one is offered as the default, so Enter keeps it), the password (not echoed; Enter keeps the one the service holds) and remembering — `[Y/n]`, where Enter means yes and only `n`, `no`, `0` or `false` means no, which also deletes a password stored earlier — plus one question the pipe cannot carry: whether the service connects at startup (`Connect automatically at startup? [Y/n]`, yes by default; the pipe stays at three lines so a script never changes a setting it did not see). Ctrl+C cancels at any question, leaves the terminal as it was and exits with status 130. Whatever stdin is, that is where the answers come from: with a pipe they are the three lines, and with nothing usable there the question fails at once rather than waiting. Nothing checks the promise for you.

Where that promise holds depends on the shell, not on the platform:

| Shell | The line that works |
| --- | --- |
| `cmd.exe`, PowerShell 5.1 and 7 | `cmd /c thunet login -i` |
| bash, zsh, sh, fish — Linux, macOS, and Git Bash on Windows | `thunet login -i` |

An interactive `cmd.exe` and PowerShell return to their prompt as soon as they have started a windowed program, and would eat the answers; `cmd /c` runs the rest of the line as a command, and cmd waits for a command's child. bash and the POSIX shells wait for a foreground child everywhere, Git Bash included, so `-i` needs no prefix there. Two Git Bash details: a single-slash switch reads as a path to that shell, so `cmd /c` typed there merely starts `cmd.exe` by itself (use the plain form, or `cmd //c` if you really want cmd), and a terminal that hands this program a pipe instead of a console can only be answered through that pipe.

`thunet login --cmd` (alias `--pwsh`) prints the Windows line and `thunet login --bash` (aliases `--zsh`, `--sh`, `--fish`) prints the POSIX one, so a terminal never needs this page. Both print one line and nothing else — the questions come from `-i`, which is why there are no per-shell blocks left to paste.

Scripts still feed the three lines through stdin, which needs no shell at all:

```bash
printf 'alice\npw\ny\n' | thunet login
```

The password never reaches `argv` and never enters the shell history; it is read from the console or from that pipe, so no process listing shows it either. `thunet login --help` is the short form of all this and `thunet login -v` the long one, with the reasoning behind the two commands.

The command is never silent. It first says which account it will use and where that came from — `account: alice (stored)` for a bare run, `account: alice (stdin, remember yes)` or `(stdin, remember no)` when a pair was piped, `account: alice (asked)` when `-i` asked — then the service's state, which names the account the service holds when it has one (`session: online as bob`, `session: authenticating as alice`, `session: offline (credential: alice)`, or a bare `session: offline`). With `-i` one more line follows, `auto connect: on` or `off`, saying what the next start will do. Every run then reports autostart, naming the entry that starts the app and, when it is disabled, how to turn it on:

```
account: alice (stdin, remember yes)
session: offline (credential: bob)
autostart: disabled (thunet.service)
  turn it on with `thunet service enable` (asks for administrator rights)
credentials: alice, saved for the next start
online
```

Machine mode names the service (`thunet.service` on Linux, the `thunet` service on Windows); a portable setup names its own login entry instead (`thunet-portable-<tag>.desktop`, or the `thunet-portable-<tag>-tray-<user>` task), because it has no service to point at, and its hint points at *Start at login* in the settings page.

A pair that was piped or asked for always produces the `credentials:` line (`saved for the next start`, `this session only`, or `NOT saved` when the pair was incomplete) before the result of the login itself. A bare `login` on a service that is already online with the same account prints `nothing to change` instead: no credential change is sent and no login is attempted. With no account anywhere — a fresh machine and nothing piped — it stops with an error that says to pipe the three lines (or use `-i`) and points at `thunet login --help`.

`thunet status` prints one object with both halves:

```json
{
  "core":   { "version": "0.1.5", "build_epoch": 1792571000, "pid": 1234,
              "uptime_secs": 812,
              "state": "Online", "env": "Campus", "ac_id": "169",
              "host": "auth.tsinghua.edu.cn",
              "credential": { "username": "1234567890", "has_password": true,
                              "remembered": true, "revision": 2, "matches": null },
              "auto_connect": true, "keep_online": true,
              "wanted_online": true, "autostart": true, "failures": 0, "frontends": 1,
              "endpoint": "/run/user/1000/thunet/control.sock" },
  "portal": { "error": "ok", "online_ip": "…", "bytes_in": … }
}
```

The `core` half describes the running service (`uptime_secs`, the network verdict in `env`, the attached frontends). If the portal query fails, `portal` is `null`, `portal_error` carries the reason, and the command exits non-zero.

Starting `thunet` while it is already running does **not** start a second copy: the existing window is brought back instead.

Global overrides: `--host <host>`, `--http`, `--timeout <secs>`, `--ip <addr>`, `--ac-id <id>`.

Precedence is **command line > the core's file > the credential store**. `--host` / `--http` / `--timeout` / `--ip` / `--ac-id` apply to the one-off commands and to a portable core (`thunet --host … core`), which is what makes a test against a fake host possible; the machine service and the window read their settings from `core.json` only, and the account and the password never come from the command line at all: `thunet login` reads them from stdin.

The password has no `argv` form at all: it is only ever read from stdin, so it never appears in the shell history or in a process listing (`/proc/<pid>/cmdline` on Linux is readable by other users, unless `hidepid=2`).

## 6. Where your data lives

The app's privacy policy is in [PRIVACY.md](PRIVACY.md).

There are two directories: the app's per-user preferences and the core's machine-wide state.

| | Per-user (app) | Machine-wide (core) |
| --- | --- | --- |
| Windows | `%APPDATA%\thunet\` | `%ProgramData%\thunet\` |
| macOS | `~/Library/Application Support/thunet/` | same as per-user (no service) |
| Linux | `$XDG_CONFIG_HOME/thunet/` (usually `~/.config/thunet/`) | `/var/lib/thunet/`, mode `0700`, owned by the service user |

Per-user files:

| File | Contents |
| --- | --- |
| `config.json` | Language, log level, theme, privacy, start-minimised. Window settings only: the account and the session policy belong to the core. |
| `crash.log` | Appended only when the window panics. |

Machine-wide files:

| File | Contents |
| --- | --- |
| `core.json` | Account name, portal host, the `https`/`ac_id`/`ip` overrides, the *Connect on startup* and *Stay online* switches, the reconnect delay, and whether the sealed credential should be loaded on the next start. **No password.** |
| `credential.bin` | The sealed account/password pair, mode `0600` / service-only ACL. |
| `key.bin` | A random 32-byte data key, mode `0600` / service-only ACL. |
| `core.log` | Diagnostics from the background core. |

Password storage is one implementation on every platform. `credential.bin` holds `MAGIC "THUNET-1" ‖ nonce ‖ ciphertext` (ChaCha20-Poly1305) with mode `0600`, under a **random 32-byte key** stored in `key.bin`. The key is never derived from the machine identity, and there is no older format: a blob with any other magic is treated as absent.

The window never opens `core.json` or the blob: it sends `SetCredentials` and receives only a `CredentialState` — `{ username, has_password, remembered, revision }` — with no password, and asks `CheckCredentials` to compare a typed candidate against the sealed one. `remembered` is what the checkbox shows, and the core records it in its own `core.json`, so a service restart still reads the blob back. This is what lets every interactive user change the shared credential without being able to read it.

The protection is the directory ACL, not the encryption:

- Windows: `%ProgramData%\thunet` gets an explicit DACL with inheritance disabled, granting only the service SID, `SYSTEM` and Administrators.
- Linux: `StateDirectory=thunet` creates `/var/lib/thunet` as `0700`, owned by the dynamic service user.

A full-disk image that includes `key.bin` (and, on Linux, the systemd host key) can still be decrypted; only a TPM-bound key or a passphrase changes that. An administrator or root can read the key or dump the core's memory in any case.

Deleting the per-user directory resets the window's preferences. The machine directory belongs to the service and is kept across upgrades and reinstalls; a real uninstall removes it, which is also how you forget the shared account.

Deleting `config.json` resets the window's settings; deleting `core.json` resets the core's (the sealed blob still knows the account, so the next start recovers it). A configuration written before the two files were split kept both owners in one `config.json`: the first start splits it in place — the core's half moves to `core.json`, and in the machine directory the old file is removed. A real uninstall (Windows *Uninstall*, `apt remove`) deletes the whole machine directory, including `credential.bin` and `key.bin`; an upgrade or a reinstall keeps it, so the account and the sealed password survive.

## 7. Installing, uninstalling, shortcuts

**THUnet is installed and removed by the operating system only** — the `.msi` on Windows, the `.deb` on Debian/Ubuntu, the pacman package on Arch, the RPM package on Fedora. The application itself never copies files or writes uninstall entries; the one thing it does register is autostart (a logon task for the tray, a service for the core), and only when you ask for it. There is no "install for me" button and no `thunet install` command. That keeps one owner per installation and avoids the two registrations fighting over the same files.

| OS | Installed executable | Registration (created by the package) |
| --- | --- | --- |
| Windows | `C:\Program Files\THUnet\bin\thunet.exe` | Windows Installer entry in *Settings → Apps*, machine-wide Start Menu entry under `%ProgramData%\Microsoft\Windows\Start Menu\Programs\THUnet`, per-user desktop shortcut, and `C:\Program Files\THUnet\bin` appended to the system `PATH` |
| Linux | `/usr/bin/thunet` | `/usr/share/applications/thunet.desktop` and an icon under `/usr/share/icons/hicolor/scalable/apps/`, both system-wide |

The MSI is per-machine (`Scope="perMachine"`), which is what a single UAC prompt at install buys: the package owns machine-wide state, so it can stop the core service before files are replaced and delete it on uninstall — a per-user package runs unelevated and can do neither, leaving a service behind that points at a deleted executable. The trade is that install, upgrade and removal all need administrator rights. The Start Menu entry is machine-wide too (spelled out under `CommonAppDataFolder`, i.e. `%ProgramData%`): WiX's `ProgramMenuFolder` resolves to the profile of whoever ran the installer, which on a per-machine package leaves a second, user-only copy next to the real one.

**How many elevation prompts to expect.** Two parts of the transaction need administrator rights and they are asked for separately. The per-machine transaction is elevated by the installer itself. Quitting the machine and stopping the running core is a different matter: `QuitAllWindows` is an immediate custom action, so it runs in the msiexec *client* process, which a double-click leaves unelevated — it shells out to `thunet --machine quit --all-sessions`, which asks for the rights the machine-wide signal and the service DACL reserve for administrators. Starting the package from an already elevated context hands the client that token up front, so the second prompt never appears:

| Started from | Fresh install | Reinstall, upgrade, uninstall | Silent (`/qn`) |
| --- | --- | --- | --- |
| Explorer (double-click) | 1 | 2 | — |
| *Run as administrator*, administrator terminal, winget | 1 | 1 | 1 |
| an ordinary shell | — | — | fails with 1925: a silent install cannot ask for elevation |

The second prompt is not an error and not a second installation: rejecting it aborts the transaction and rolls everything back, accepting it lets the same installation continue. It exists because ordinary interactive users may only *query* the service — starting and stopping stay administrator-only — so the trade is one extra consent rather than letting any logged-on user stop the background core. If you would rather never see it, start the package elevated; the alternative is the `Privileged` property, which elevates the msiexec client itself and therefore runs the whole installer interface with administrator rights for the length of the install.

Settings are **per user** (`%APPDATA%\thunet`), while the core's account, portal host and sealed credential live in the machine directory (`%ProgramData%\thunet`). The service is registered by the application on the first *Start with the system* or the first click on the status page's **Start** (administrator), not by the MSI; the MSI stops, repoints and restarts it during upgrades.

Uninstalling while THUnet is running is safe: the MSI asks every window to quit through the app's own quit command (`thunet --machine quit --all-sessions`, executed hidden). It raises a machine-wide signal that needs no running core — windows in other sessions and other users' accounts poll it and end themselves — and asks for elevation through UAC when the installer's step does not already have it. Each window answers with its session and whether it was open or in the tray; the elevated command writes that to the machine directory. Closing a window would only hide it, and killing it would skip its shutdown. The same command then stops the service through the Service Control Manager (`ControlService`, then waits for the process to be gone) and records whether it was running, all before any file is touched. No external tool is spawned for either step, so nothing flashes a console window. A real uninstall then removes the service, deletes the machine directory (`%ProgramData%\thunet`, including `credential.bin` and `key.bin`), and finally removes the files, the shortcuts, the Start Menu folder and the install directory. A major upgrade stops the service the same way but keeps the registration and the machine state — and then points the registration at the executable that was just installed, so a package that moves the file does not leave the SCM launching a stale path; the tray logon task is rewritten the same way on the next launch. On an upgrade or a reinstall, a commit action — SYSTEM, and only for a transaction that succeeded — runs `thunet --machine service-restore`: it starts the core again if the stop recorded it as running, then reads the window record and starts `thunet.exe --visible` or `--minimized` in each session with `CreateProcessAsUser`, which is why the restored windows keep the state they had.

On a first install, an interactive install (UILevel ≥ 4) starts the app once the transaction is finished. It does so through the desktop shell's own `ShellExecute` (the WiX util extension's `WixUnelevatedShellExec`), which runs the tray with the user's own token instead of inheriting the installer's elevation — asking `explorer.exe` to do it opened a folder window instead of the app on some machines. A silent first install (`msiexec /qn`, winget) starts nothing, so it never hijacks a desktop. An upgrade or a reinstall does not take this path: the windows it closed are restored from the record instead (below), so the app is not started twice and a machine where it was not running stays quiet.

The `.deb` does the same through `prerm` and `postinst`, the pacman package through its `.INSTALL` scriptlet (`pre_upgrade` / `post_upgrade`), and the RPM package through `%pre` / `%post`. `prerm` runs the same quit command as root, so no prompt is involved; every machine-mode window answers the machine-wide signal on the same connection (the kernel reports its uid), and the elevated quit writes those answers to `/run/thunet-quit-record` and then stops the core, recording whether it was running in `/run/thunet-core-was-running`. On an upgrade or a reinstall, `postinst` runs `thunet --machine service-restore`: that one command starts the core again when the marker says it was running, then reads the window record and starts each window through the user's own systemd manager (`systemd-run --user --machine=<user>@.host … thunet --visible`/`--minimized`), which inherits the graphical session's `DISPLAY`/`WAYLAND_DISPLAY` without the installer having to guess them. A user who is not logged in is skipped, and portable windows are never recorded. Interactive and silent installs behave the same: the core comes back if it was up, and each window comes back in the state it was in — hidden ones in the tray, open ones on screen.

Autostart registration is split by platform, but the rule is the same on both: **installing the package registers nothing that runs**. The Linux package ships the system unit and leaves it disabled; on Windows the service does not even exist until the app creates it. The core is registered the first time you pick a service mode or click **Start** (administrator), and the tray entry is per user. An upgrade keeps the previous state, and the running state is what decides: the machine-wide quit stops the core and writes down whether it was running, and the same `service-restore` that puts the windows back starts it again only then. Autostart is not consulted, so a `demand` service or a disabled unit that the user started by hand comes back too, and a service set to start at boot that the user stopped stays stopped. The state is read back from the OS instead of stored in `config.json`. There are two entries (tray and background service) and three modes:

| Mode | Linux | Windows |
| --- | --- | --- |
| **Off** | nothing registered | nothing registered |
| **Service only** | systemd system unit `thunet.service` enabled; starts at boot, before anybody logs in | the `thunet` **service** (virtual account `NT SERVICE\thunet`, start type `auto`): up before the login screen, no tray icon |
| **Service and tray** | unit + `~/.config/autostart/thunet.desktop` | that service + a per-user `thunet-tray-<user>` logon task |

There is deliberately no tray-only mode: the tray never starts a core by itself, so an icon without a service could only report "not running".

| OS | Autostart entry |
| --- | --- |
| Windows | The core is a **service** (`thunet`, virtual account `NT SERVICE\thunet`, `SERVICE_WIN32_OWN_PROCESS`) that the Service Control Manager starts at boot — before anyone logs on, which a logon task cannot do. Its state lives in `%ProgramData%\thunet`. The tray stays a per-user Task Scheduler logon task (`thunet-tray-<user>`, no delay, `InteractiveToken` + `LeastPrivilege`), which is what keeps the per-user state and the tray in the user's own session. Registering, starting and stopping the service takes administrator rights. |
| Linux | Tray: `~/.config/autostart/thunet.desktop`, started by the desktop session (XDG autostart), which every desktop honours, including the ones that never pull `graphical-session.target`. Core: a systemd **system** unit with `DynamicUser=yes` and `StateDirectory=thunet`; registering, starting and stopping it needs administrator rights (pkexec/polkit). |
| macOS | A LaunchAgent managed by the `auto-launch` crate; the core itself is started on demand (`thunet core`, `thunet service start`, or the status page's *Start* button). |

The package ships the system unit; a portable install can write it with `thunet service install` (administrator). `systemctl start|stop|status thunet` works without visiting the settings page. `thunet service <action>` wraps both platforms in the same verbs:

| Action | Linux | Windows |
| --- | --- | --- |
| `install` / `uninstall` | write / remove the system unit | create / delete the service, administrator only |
| `enable` / `disable` | put it in the boot path | set the service start type to `auto` / `demand`, administrator only |
| `start` / `stop` / `restart` | `systemctl …`, administrator only | `StartServiceW`, `ControlService`, administrator only |
| `status` | `systemctl status` | `QueryServiceStatusEx` + `QueryServiceConfig` |

Once the core is registered it belongs to systemd / the Service Control Manager: the frontend only reconnects to it and never spawns one behind the manager's back. `enable` and `disable` only decide what happens at the **next** boot; they never start or stop the running core — that is what `start` and `stop` are for. In portable mode (`THUNET_STATE_DIR`) there is no machine service to address: `enable`, `disable` and `status` operate on the app's own login entry (the CLI half of *Start at login*), `start`, `stop` and `restart` run and end a core of that state directory (a process of its own, which the host and an open window attach to), and only `install`/`uninstall` are refused; `thunet --machine service …` is the explicit way to the machine service.

On Linux the unit is written on first start even with autostart off, so `thunet service start|stop|status` works right away. On Windows the service is created by `thunet service install` (or by picking a service mode, or by the status page's **Start**), and `start|stop|status` then work without any further prompt.

The only self-service action left is the desktop shortcut: **Create desktop shortcut** on the Settings page, or `thunet shortcut`, which puts a launcher for the running executable on your desktop (on Linux it also marks the `.desktop` file as trusted so GNOME will launch it).

To remove THUnet: *Settings → Apps → THUnet → Uninstall* on Windows, `sudo apt remove thunet` on Debian/Ubuntu, `sudo pacman -R thunet` on Arch, or `sudo dnf remove thunet` on Fedora. Your settings in `%APPDATA%\thunet` are left alone; delete that directory if you want a clean slate. Uninstalling needs no preparation on Windows: the package stops the tray and the core service, deletes both registrations (the service and the `thunet-tray-<user>` logon task) and removes the `PATH` entry. The `.deb` runs the same `thunet --machine quit --all-sessions` from `prerm`, the pacman package from `pre_remove`, and the RPM package from `%preun`, so windows end before the files are replaced even when the core is already stopped; a portable window is left running, because it belongs to a state directory rather than to the machine service. Turning *Start with the system* off first is harmless but not required.

## 8. Installing with winget

winget can install THUnet if a package manifest exists for it. There are three levels, from "just for me" to "available to everyone":

### 8.1 Already published (nothing to do)

Once the manifests are merged into the community repository this is all it takes:

```
winget install --id THUnet.THUnet -e
winget upgrade --id THUnet.THUnet -e
winget uninstall --id THUnet.THUnet -e
```

### 8.2 Install from the local manifests (no publishing)

This repository generates the manifests next to the MSI:

```
pixi run -e package winget         # -> dist/winget/*.yaml
```

Then, **in an elevated terminal** (the feature is off by default):

```
winget settings --enable LocalManifestFiles
winget validate --manifest dist\winget
winget install --manifest dist\winget
```

The generated `InstallerUrl` points at a GitHub release that has to exist; pass `-BaseUrl` to change it:

```
pwsh -File scripts/winget_manifest.ps1 -BaseUrl https://github.com/<you>/thunet/releases/download/v<version>
```

### 8.3 Publishing so anyone can `winget install THUnet.THUnet`

1. Upload `dist/thunet-<version>-x64.msi` to a release; keep the asset name stable — the manifest hash must match the exact bytes.
2. Regenerate the manifests with the real `-BaseUrl`, so `InstallerSha256` matches the uploaded file.
3. Submit them: the release workflow does it with `scripts/winget_submit.ps1`, which creates a branch on the fork and opens the pull request through the GitHub API without syncing the fork's `master` (syncing it hits `.github/workflows` changes and needs the `workflow` token scope). By hand you can run `WINGET_TOKEN=<GitHub PAT> pwsh -File scripts/winget_submit.ps1`, use [`wingetcreate`](https://github.com/microsoft/winget-create): `wingetcreate submit --token <GitHub PAT> dist/winget`, or open a pull request that adds the three YAML files under `manifests/t/THUnet/THUnet/<version>/` in [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs).
4. After the automated validation passes and the PR is merged, `winget search THUnet` finds the package and install/upgrade/uninstall work as in 8.1.

Things the community repository will check: the installer URL must be public HTTPS, the SHA256 must match, the package must install **and** uninstall silently (`/qn` — the MSI does), and `Publisher` / `PackageName` should match what the installer writes to *Installed apps* (`THUnet contributors` / `THUnet`).

Two details exist only for the installation-validation step, and removing them brings back the `Validation-Executable-Error` label:

- `packaging/thunet.wxs` sets `ARPINSTALLLOCATION` so *Installed apps* records an `InstallLocation`; MSI never writes one on its own, and without it nothing can locate the installed executable.
- `scripts/winget_manifest.ps1` declares `thunet.exe` as the `InstallationMetadata` `launch` file with `InvocationParameter: --version`. THUnet is a tray client: started without arguments it stays resident until the user quits, which reads as a hung/failed program for anything that executes installed binaries. `--version` prints the version and exits 0 in well under a second.

> A package cannot be published for a version whose artifact is not reachable yet, so upload the release **before** opening the pull request.

Steps 1–3 are automated by [`.github/workflows/release.yml`](.github/workflows/release.yml): push a tag that matches `Cargo.toml` (`git tag v0.1.1 && git push origin v0.1.1`) and the workflow builds the MSI, publishes it with the generated manifests, and opens the `winget-pkgs` pull request when a `WINGET_TOKEN` secret (classic PAT with `public_repo`) is configured.

## 9. How the network login actually works

Everything is plain HTTP(S) against the portal — no browser and no JavaScript. The full walkthrough lives in **[docs/protocol.md](docs/protocol.md)**: network detection, `ac_id` discovery, the challenge token, `{MD5}` / `{SRBX1}` encoding, the checksum, session verification, the status poll and the portal error codes.

The implementation is in `src/srun.rs` (protocol) and `src/session.rs` (state machine); `src/crypto.rs` holds MD5/SHA-1/XXTEA. Nothing there is required to use the app.

## 10. Building from source

Prerequisites: Rust 1.90 or newer (edition 2024) and a C toolchain for the windowing dependencies. The repository pins everything through [pixi](https://pixi.sh):

```
pixi run -e dev prepare-eframe
pixi run -e dev cargo build --release
pixi run -e dev cargo test
pixi run -e dev cargo fmt
```

The window uses `eframe 0.37.0` with a small hidden-window visibility fix in `patches/eframe-0.37.0-hidden-visibility.patch`. `pixi run -e dev prepare-eframe` applies it to the pristine crate in the git-ignored `local/eframe`, which `[patch.crates-io]` feeds to Cargo; run it once after a fresh clone or whenever the patch changes, and the directory can be deleted and rebuilt the same way.

Editing with rust-analyzer needs one extra step, because the toolchain lives inside the pixi environment (Windows `Library/bin`, Linux `bin` plus the GTK `PKG_CONFIG_PATH`) and rust-analyzer is a separate process that cannot see it. `pixi run -e dev vscode-settings` writes the local, git-ignored `.vscode/settings.json` with this machine's paths, so the editor gets completion, hover, go-to-definition and diagnostics without being started from a pixi shell. The same command also writes the git-ignored `.zed/settings.json`, which hands the same environment to Zed's rust-analyzer.

The release profile uses `lto`, `opt-level = "z"`, `codegen-units = 1`, `panic = "abort"` and `strip`, so the result is a single self-contained executable with no runtime assets — the window, tray icon and fonts are all created at runtime.

### Building the installers

Packaging lives in the `package` pixi environment and produces everything in `dist/`:

```
pixi run -e package msi        # Windows: thunet-<version>-x64.msi       (WiX v5)
pixi run -e package msi-debug  # Windows: thunet-<version>-x64-debug.msi (debug binary, fast)
pixi run -e package deb        # Debian/Ubuntu: thunet_<version>-1_amd64.deb
pixi run -e package deb-debug  # Debian/Ubuntu: thunet_<version>-1debug_amd64.deb (debug binary, fast)
pixi run -e package tarball    # any Linux: thunet-<version>-linux-x64.tar.gz
pixi run -e package pacman     # Arch Linux: thunet-<version>-1-x86_64.pkg.tar.zst
pixi run -e package rpm        # Fedora: thunet-<version>-1.x86_64.rpm
```

The `.deb`, the tarball, the pacman package and the RPM package follow the machine: on an arm64 host the same commands produce `thunet_<version>-1_arm64.deb` (and `-1debug_arm64`), `thunet-<version>-linux-arm64.tar.gz`, `thunet-<version>-1-aarch64.pkg.tar.zst` and `thunet-<version>-1.aarch64.rpm`, because `cargo-deb` takes the architecture from the target and the scripts from `uname -m`. `linux-aarch64` is a declared platform, so the GTK stack and the packaging tools resolve natively there; CI builds both architectures on matching native runners (`ubuntu-22.04` and `ubuntu-22.04-arm`) and publishes both `.deb` files, both tarballs, both pacman packages and both RPM packages.

Sources:

| Path | Purpose |
| --- | --- |
| `packaging/thunet.wxs` | WiX v5 source of the per-machine MSI |
| `scripts/build_msi.ps1` | Reads the version and drives `wix build` |
| `scripts/build_tarball.sh` | Reads the version and packs the tarball |
| `scripts/build_pacman.sh` | Reads the version and packs the pacman package with tar + zstd (no makepkg needed) |
| `packaging/arch/install` | The pacman package's `.INSTALL` scriptlet: upgrade quit/restore and removal cleanup |
| `scripts/build_rpm.sh` | Reads the version and drives `cargo generate-rpm` (no rpmbuild needed) |
| `packaging/rpm/` | The RPM `%pre` / `%post` / `%preun` / `%postun` scriptlets: upgrade quit/restore and removal cleanup |
| `Cargo.toml` → `[package.metadata.deb]` | Debian control fields and file list |
| `Cargo.toml` → `[package.metadata.generate-rpm]` | RPM file list, Fedora Requires and scriptlet paths |
| `build.rs` | Embeds `assets/thunet.ico` (and the version block) into the exe |
| `assets/thunet.ico`, `assets/thunet.svg` | Icons used by the packages and shortcuts |
| `assets/thunet.desktop` | Launcher entry installed by the `.deb`, pacman and RPM packages |
| `assets/completions/` | bash/zsh/fish completion scripts installed by the `.deb`, pacman and RPM packages; a unit test keeps them in sync with the CLI |
| `scripts/make_icon.py` | Regenerates the icon assets for Windows, Linux and Android (`pixi run -e tools python scripts/make_icon.py`) |
| `scripts/prepare_eframe.py` | Applies `patches/eframe-0.37.0-hidden-visibility.patch` to `local/eframe` (`pixi run -e dev prepare-eframe`) |
| `scripts/android_build.sh` | Builds the Rust core into `android/app/src/main/jniLibs` (called by Gradle and by `pixi run -e android apk-debug`) |

Notes:

- **The version has one source of truth: `Cargo.toml`.** The packaging scripts read it and pass it on (`wix build -d Version=…`, `cargo deb`, the tarball, pacman and RPM names), so nothing has to be edited by hand when bumping. An ad-hoc build can override it: `pwsh -File scripts/build_msi.ps1 -Version 0.2.0`, `bash scripts/build_tarball.sh 0.2.0`, `bash scripts/build_pacman.sh 0.2.0` or `bash scripts/build_rpm.sh 0.2.0`.
- **`msi-debug` packages `target/debug/thunet.exe`** (`build_msi.ps1 -BinPath … -Suffix -debug`) and skips the release profile's LTO, which is what makes the local loop slow. The resulting installer has the same product identity and install location as the release one, so installing it replaces whatever is installed; the settings footer shows `Debug` to make that obvious.
- **`deb-debug` packages a debug build of the same `.deb`.** cargo-deb refuses the built-in `dev` profile, so the build uses the `pkgdebug` profile (`target/pkgdebug/`, debug assertions and symbols kept, `--no-strip`); the `1debug` revision names the file and sorts above the release package, and the settings footer shows `Debug`.
- `dotnet` and WiX are installed inside `.pixi/` — nothing is added to your global .NET tool list and no admin rights are needed.
- Binaries are unsigned; Windows SmartScreen will warn on first run until a code signing certificate is used (`signtool sign /fd sha256 ...`).

### Building the Android APK

The Android port keeps the same crate: one Activity, egui for the UI, and the core in the app's own process (the portable layout), so the protocol code is untouched. It needs the `android` pixi environment (JDK 21), an SDK with platform 36 and an NDK, and the two Rust targets (`rustup target add aarch64-linux-android x86_64-linux-android`):

```
pixi run -e android apk-debug          # android/app/build/outputs/apk/debug/app-debug.apk
pixi run -e android apk-release        # android/app/build/outputs/apk/release/app-release.apk
```

The Android tasks also run `prepare-eframe` first; when invoking Gradle directly, run `pixi run -e android prepare-eframe` once beforehand.

What that runs:

1. `./gradlew assembleDebug` depends on the `cargoNdkDebug` task, which calls `scripts/android_build.sh debug` → `cargo ndk -t arm64-v8a -t x86_64 -P 33 -o android/app/src/main/jniLibs build`.
2. Gradle then assembles the APK (`applicationId io.github.yjmthu.thunet`, `minSdk 33`, `targetSdk 36`) with the launcher icon from `scripts/make_icon.py` and the narrow `network_security_config`.

The script finds the SDK through `ANDROID_HOME`, `sdk.dir` in `android/local.properties` (git-ignored) or `$HOME/Android/Sdk`, and `cargo-ndk` picks the newest NDK under it. Passing `-PnoRust` to Gradle skips the Rust step when the `.so` files are already current; a machine that needs a proxy for Google Maven puts `systemProp.https.proxyHost` / `systemProp.https.proxyPort` in its own `~/.gradle/gradle.properties`, never in `android/gradle.properties`, which is shared.

Install it by sideloading:

```
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n io.github.yjmthu.thunet/.ThunetActivity
```

Notes:

- **ABIs.** Debug carries `arm64-v8a` and `x86_64` (the emulator); release is `arm64-v8a` only. The filters are declared per build type on purpose: a list in `defaultConfig` is merged with them, which once put a stale x86_64 debug library into a release APK.
- **Signing.** Release builds read `android/keystore.properties` (git-ignored), which points at a keystore kept outside the repository; without that file `assembleRelease` still builds, but unsigned. The key *is* the update identity: an installed app only accepts a newer APK signed with the same key, so back the keystore and its passwords up somewhere safe, and uninstall a debug build before installing a release one.
- **Versions.** `versionName` comes from `Cargo.toml` and `versionCode` is `major * 10000 + minor * 100 + patch` (0.1.5 → 105), so the APK follows the same single source of truth as the desktop packages.
- **Cleartext.** Only the five names in `android/app/src/main/res/xml/network_security_config.xml` may use plain HTTP: the three connectivity probes and the two portal names. Unknown HTTP portals are therefore not followed, which is acceptable for a THUnet client and keeps the rest of the app HTTPS-only.
- **What the Activity reports.** Insets, the system night mode and the default network's link all come from Java, because a `NativeActivity` reaches those APIs only through JNI. The first two arrive as small files in `files/`, read by `src/ui.rs` (insets) and `src/theme.rs` (`theme.txt`). The link is pushed instead: `ThunetApp` calls `Native.setLink` on every network change and once at start, the core keeps that text in memory and the push is also what wakes it, so nothing looks at the route table and nothing is written to disk.
- **Touch.** A 450 ms hold anywhere on a log row (the blank space after a short line counts) tints that row, ticks the phone and opens its menu (Copy line / Copy all); the row stays tinted while the menu is open, so the target is never a guess. A second hold on another row extends the tint to every line between them, and the menu then offers only **Copy selected lines (n)**. A tap elsewhere closes the menu and clears the tint. The desktop's left button holds exactly the same way.
- **Credential fields.** Both rows are ordinary egui text fields, so the settings page keeps its look. Three things are bridged. The pair is published to the autofill framework as a *virtual view structure* (hints, the on-screen rectangle of each field, and its current value), which is what makes a password manager's dropdown and save prompt appear. The keyboard talks to the same invisible host through an `InputConnection`: composition and candidate commits become egui IME events, so Sogou's “red” really lands in the field. And a long press on a field pastes the system clipboard into it.
- **Which link.** While a Wi-Fi network is connected, the app binds its process to it (`ThunetApp`). Android keeps cellular as the default network while the campus Wi-Fi is not yet validated, and without the binding the probes and the portal login would ask the carrier instead of the campus gateway — the status page would claim there is no campus portal. The `Link` row reports the bound link.
- **Back.** Back takes one step inside the window before it leaves the task: a long-press menu, the switch confirmation or the device list closes first, then the settings page returns to the status page, and only then does the task go to the background. The step is answered by Rust (`Native.backPressed`) so the system gesture and the button behave the same. The task is never finished: the Android event loop can only be created once per process, so a finished Activity would leave the next launch on the splash screen while the core kept running.
- **Background (default off).** How much of the app stays behind mirrors the desktop's autostart triad: *Off* (nothing), *Wi-Fi change* (the core wakes on a network change, no notification) and *Resident* (a foreground service with a silent, low-importance notification, plus a start at boot). Android only keeps a process alive after the task is swiped away in the last case. `Stay online` is unaffected by this: it decides whether the core signs back in, exactly as on the desktop.
- **Wi-Fi change.** A live callback covers every change while the process lives; a one-shot network request wakes it the next time Wi-Fi appears (armed only while offline), and a 15-minute WorkManager job covers the rest. Nothing wakes the app after "Force stop", and a process killed while online may wait for that job — that is the price of having no notification.
- **Resident.** Choosing it asks for the notification permission first; a refusal drops back to *Wi-Fi change* and the row says so. The notification opens the app and carries *Disconnect* and *Stop keep-alive* (which returns to *Wi-Fi change*).
- **802.1X sessions need no permission.** The portal's own answer says which service opened a session (`domain`), so nothing reads the Wi-Fi name: no location permission, and no wrong verdict when a phone shares its own campus session to this machine over a hotspot.
- **Device list.** The login reports `AndroidOS` and the portal's phone/tablet category, so the status page's device list shows a type where it used to be empty.
- **Settings.** The system back gesture (edge swipe) or the back arrow leaves the settings page for the status page; the same gesture closes an open menu, the device list and the switch confirmation first.
- **Notifications.** Only the resident notification exists; login failures stay in the log, never in the shade.

## 11. Project layout

| File | Responsibility |
| --- | --- |
| `src/main.rs` | CLI entry, console/panic plumbing, GUI launch |
| `src/srun.rs` | portal HTTP client, `ac_id` detection, request building |
| `src/crypto.rs` | MD5, SHA-1, XXTEA and the portal base64 alphabet |
| `src/session.rs` | state machine: refresh, login, logout, backoff |
| `src/ui.rs` | window process: egui window, toasts, log strip |
| `src/config.rs` | settings load/save, platform paths |
| `src/secret.rs` | sealed credential file (one implementation for every platform) |
| `src/single.rs` | single-instance guard and the host/window doorbells |
| `src/shortcut/` | desktop shortcut creation per platform |
| `src/i18n.rs` | Chinese/English strings |
| `src/logline.rs` | log record and `[YYYY-MM-DD HH:MM:SS] [LEVEL] msg` rendering |
| `src/android.rs` | Android entry point: state directory, logging, panic hook, `android_main` |
| `src/tray_host.rs` | desktop tray host: tray icon, core link, window process lifecycle |
| `src/tray.rs` | tray icon façade for the tray host |
| `android/` | Gradle project: `ThunetActivity`, manifest, network security config, icons |
| `docs/protocol.md` | SRun3K login walkthrough (see §9) |
| `packaging/`, `scripts/` | installer sources and helper scripts |

## 12. Limits and notes

- Only the campus portal protocol is implemented; there is no 802.1X or VPN support.
- The saved password is sealed with a **random per-install key** (`key.bin`), and both it and `credential.bin` live in a directory only the service account and administrators can read: other users cannot read or copy it, and the control channel has no read-back command. An administrator/root can read the key or dump the core's memory, and a full-disk image without TPM binding can be decrypted. Section 13 explains the threat model and the ACL requirements.
- **“Connected before login” no longer depends on a user's home directory.** The core's state is in `%ProgramData%\thunet` / `/var/lib/thunet`, created by the installer or by systemd's `StateDirectory=` before the core starts. An encrypted home directory is irrelevant to the machine-wide service.
- The client trusts the portal's TLS certificate; `--http` exists for debugging only.
- On Linux the core is a **systemd** unit (`DynamicUser=`, `StateDirectory=`, `Restart=always`), so a running systemd is a requirement. None of the `.deb`, the pacman package or the RPM package depends on the `systemd` package: that would conflict with sysvinit distributions, and a package dependency cannot express "systemd is *running*" (WSL and containers have the package without the daemon). Without systemd only a portable `thunet core` works, and the service modes plus the status page's *Start* report a failure.
- On Windows the core runs as a **service** under the virtual account `NT SERVICE\thunet`, because only a service can start before a login. It reads `%ProgramData%\thunet` (the path travels as `--state-dir`), and its control pipe is machine-wide: interactive users may read state and drive the session, while start/stop and registration stay administrator-only.
- The single-instance guard brings the existing window back on every platform: Windows rings a session-local event, and on Linux/macOS the second launch leaves a marker file that the running instance polls, so the window is raised from inside the process that owns it.
- After an upgrade plus a service restart (`systemctl restart thunet`), a window still running the old build compares the two build stamps and relaunches itself on the new binary. A restart with the same build, or a copy whose own file was not replaced, leaves the window untouched.
- Right-click in the log strip copies whole lines; free-form selection copy uses the usual `Ctrl+C`.

## 13. Shared machines: the multi-user design

### 13.1 One machine, one core

The network session is a property of the machine (the portal authenticates the outgoing IP), so the core has to be too. Every logged-in user gets a tray/window; all of them talk to the same core.

```mermaid
flowchart LR
  subgraph M["Machine"]
    core["thunet core<br/>Windows: service account<br/>Linux: User=thunet"]
    state[("machine state<br/>%ProgramData%/thunet<br/>/var/lib/thunet")]
    core --> state
  end
  subgraph A["User A session"]
    ta["tray / window A"]
    pa[("A prefs<br/>%APPDATA% / ~/.config")]
    ta --> pa
  end
  subgraph B["User B session"]
    tb["tray / window B"]
    pb[("B prefs")]
    tb --> pb
  end
  ta <-->|"global endpoint + peer identity"| core
  tb <-->|"global endpoint + peer identity"| core
```

Invariants:

- exactly one core per machine; it belongs to the machine, not to the user who installed or enabled it;
- any interactive user can drive the session: connect, disconnect, refresh, read status, change the shared credential;
- only the core can read or write the credential; no frontend can read it back;
- installing, removing, enabling/disabling at boot and starting/stopping the service require administrator rights;
- the tray entry is per user and needs no elevation.

### 13.2 Endpoint and peer identity

| | Windows | Linux |
| --- | --- | --- |
| Endpoint | service: `\\.\pipe\thunet-control` (global namespace); portable core: `\\.\pipe\thunet-control-<user>-<state tag>` | abstract socket `@thunet-control` (global in the network namespace); portable core: `$XDG_RUNTIME_DIR/thunet-<state tag>/control.sock` |
| Who may connect | service pipe: `SYSTEM`/`Administrators` full, `INTERACTIVE` (the well-known SID for users logged on interactively) read/write; portable pipe: only the user who started it | no file permissions; any local uid can connect |
| Peer identity | `ImpersonateNamedPipeClient` → token SID + session id | `SO_PEERCRED` → `ucred{pid,uid,gid}` |
| Server identity | `GetSecurityInfo` on the pipe handle → owner SID | `SO_PEERCRED` on the connected socket → server uid |
| Policy | keep the service's own account out; whoever the DACL admitted is a frontend (the session id is only a label, because an SSH shell runs in session 0) | **any local uid**: the abstract socket carries no permissions and there is no logind lookup, so every account on the machine may drive the shared core |

Both directions are checked. The core verifies that the caller is not the service's own account: the pipe DACL has to grant that account `FILE_CREATE_PIPE_INSTANCE`, so without the check it could pose as a frontend. Who may connect at all is the DACL's decision, and it already covers every logged-on user — a shell reached over SSH included, whose processes run in session 0, which is why the session id is not part of the policy. The window verifies that the process on the other end really is the service. Without the second check, a user could bind the free endpoint while the service is stopped and collect `SetCredentials` from other users' windows.

The two platforms are not equally strict, and the table says so: on Linux the frontend-to-core check reduces to "the caller is local", because the abstract socket has no permissions and `is_interactive()` answers `true` for every uid. Any account on the machine can therefore send `Connect`, `Disconnect` or `SetCredentials` to the shared core, and read its state — the same accounts that could already edit `/var/lib/thunet` once they are root, and root can do anything on either platform. Tightening this (only uids with an active logind session) would need a D-Bus dependency and is deliberately not implemented.

A filesystem socket (`$XDG_RUNTIME_DIR/thunet/control.sock`) is deliberately not used once the core is machine-wide: it is per user, so a second user's core would bind a different path and the "one core" rule would silently fail. An abstract socket has the same global-name property as a named pipe without needing a writable shared directory.

### 13.3 What needs administrator rights

| Operation | Windows | Linux |
| --- | --- | --- |
| install / uninstall | MSI | `apt` (via `dpkg`) |
| register / remove the service | `sc create` / `sc delete` | unit file in `/usr/lib/systemd/system` |
| enable / disable at boot | `sc config start= auto` or `start= demand` | `systemctl enable` / `disable` |
| start / stop | SCM (`SERVICE_START` / `SERVICE_STOP`), **administrator** | `systemctl start` / `stop` (polkit), **administrator** |
| change what the core runs as, or its state dir | `sc config binPath=` | unit file |
| change the portal host / TLS mode | installer / administrator only | installer / administrator only |
| change the shared account/password | no | no |
| connect / disconnect / refresh / status | no | no |
| "start the tray at my login" | no | no |

If zero-elevation recovery after the core is stopped were required, both sides would have to be opened up: on Windows, grant `INTERACTIVE` (the well-known SID for users logged on interactively, mentioned above) start/stop rights on the core service's DACL; on Linux, add a polkit rule that allows only `start` and `stop` on `thunet.service`. This project chooses the stricter side: **starting and stopping the core is administrator-only on both platforms**. The service manager starts it at boot and restarts it after a crash; the window can only ask the elevation helper, and the control channel has no command that stops the core.

The machine core has no `Shutdown` command on the control channel: the status page's *Stop* button calls SCM / systemd through the elevation helper, so the same authorization applies everywhere. A portable core does accept `Shutdown`: a hosted one stops its own core thread and leaves the tray host (and its window) running, and a hand-started `thunet core` exits. After the frontend disconnects, no frontend starts a machine core on its own. A core that exits by itself (fatal error, upgrade) is restarted by the service manager.

`host` and `https` are **machine configuration**, not user preferences. Letting an ordinary user change `host` would let them point the core at a portal they control and read the password: the SRun login encrypts `info` with a token chosen by the server, so the server can always decrypt it. The window and the control channel expose no way to change these values.

### 13.4 State and credentials

| | Windows | Linux |
| --- | --- | --- |
| Machine state | `%ProgramData%\thunet` | `/var/lib/thunet` |
| Permissions | explicit DACL, inheritance disabled: service SID + Administrators | `0700`, owner `thunet` (`StateDirectory=thunet`, `StateDirectoryMode=0700`) |
| Contents | `core.json` (no password), `credential.bin`, `key.bin`, `core.log` | same |
| Per-user prefs | `%APPDATA%\thunet` (language, log level, theme, privacy, start-minimised) | `~/.config/thunet` |

The UI never opens `credential.bin`: it sends `SetCredentials` and receives only `{ username, has_password }` back. The core writes the file atomically with the service's own token. That is what makes "any user may change the shared credential, no user may read it" possible at all.

### 13.5 Can another user decrypt the password?

**Not if the permissions are right — and the encryption is not what stops them.**

- Open source changes nothing here (Kerckhoffs's principle): the format is public either way. Secrecy has to come from the key and from who can read the file.
- The machine directory enforces the boundary explicitly:
  - Windows: do not rely on `%ProgramData%`'s inherited ACL (it lets `Users` read); create the directory with an explicit DACL and disable inheritance. Verify with `icacls "C:\ProgramData\thunet"`.
  - Linux: `StateDirectory=thunet` creates `/var/lib/thunet` as `0700`; a `create_dir_all` under `/var/lib` uses the umask and usually ends up `0755`. Verify with `ls -ld /var/lib/thunet`.
- Encryption still has a job beyond permissions:
  - the **random** 32-byte data key in `key.bin` (`0600`, same ACL) makes a copied `credential.bin` alone useless;
  - optionally wrap that key with the OS: `systemd-creds` (host key, optionally TPM2) on Linux, or CNG/DPAPI on Windows. This is not implemented yet; the directory ACL is the current boundary.

Threat model:

| Who | Can read the password? | Why |
| --- | --- | --- |
| another local user | no | directory/file ACL; the control channel has no read-back command |
| the account running the core | yes | it has to decrypt it to log in |
| root / Administrator | yes | can read the key, impersonate the service, or dump its memory; no local scheme prevents this |
| a stolen disk or backup | only with `key.bin` | the blob alone is useless; an image that includes the key can be decrypted |

If the threat model includes administrators or disk theft, the only real step up is a TPM-bound key or a passphrase; both break unattended startup, which is the reason the core runs as a service in the first place.

Two more practices for shared machines:

- **The password has no `argv` form.** It is only ever read from stdin (three lines into `thunet login`), so it never appears in the shell history or in a process listing — `/proc/<pid>/cmdline` on Linux is readable by other users unless `hidepid=2`. Use the window, `thunet login`, or the pipe form above.
- The control channel is local (named pipe / Unix socket), and the password crosses it in plaintext, but it is not reachable from the network and other users cannot read the stream of a connection they do not own. The security boundary is the peer check plus the credential file's ACL.

### 13.6 Upgrade and removal

- Windows: the installer creates the service with `--state-dir %ProgramData%\thunet`, an explicit DACL, start type `auto` and restart-on-failure. Upgrading rewrites `binPath` and the DACL, not just the executable, so an existing registration points at the new image.
- Linux: the package ships a system unit with `DynamicUser=yes` and `StateDirectory=thunet`; `postinst` runs `systemctl enable --now thunet.service`.
- This version does not migrate older layouts. If an older per-user install left a `credential.bin`, `key.bin` or `systemd --user` unit behind, remove it by hand before enabling the service; leftover files are simply ignored.
- A real uninstall removes the machine directory: on Windows the MSI runs `service-purge` after deleting the service, on Linux `postrm` removes `/var/lib/thunet`. The account, `credential.bin` and `key.bin` therefore do not outlive the package. An upgrade, a repair or a reinstall keeps them.
- Portable/dev mode keeps `--state-dir` and a core that runs inside the tray host's own process; it is not the supported multi-user configuration. Because every autostart mode registers something with systemd / the SCM, the settings page hides that row in portable mode (the core ends with the tray host) and offers *Start at login* instead. `thunet service enable|disable|status` act on that login entry; `start`, `stop` and `restart` run and end a core of the state directory as a process of its own (which the host and an open window then attach to), and only `install`/`uninstall` are refused. Adding `--machine` to any command makes it ignore `THUNET_STATE_DIR` for that one invocation (`thunet --machine service start` from a portable shell), which is also what the Windows installer passes to `quit`, so a variable inherited from the shell that started msiexec cannot retarget it at a portable endpoint.

## 14. License

MIT — see [LICENSE](LICENSE). The name "THUnet" refers to the campus network, not to an affiliation with Tsinghua University.
