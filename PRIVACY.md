# THUnet Privacy Policy

Last updated: 2026-12-17

THUnet is an open-source client for the Tsinghua University campus network (SRun portal), distributed from [github.com/yjmthu/thunet](https://github.com/yjmthu/thunet). This policy covers the THUnet application for Windows, Linux, macOS and Android and explains what personal information the app handles, why it handles it, where it goes, how it is protected and how you delete it.

The project operates no servers and receives no data from the app. There is no telemetry, no analytics, no crash reporting and no update check. Everything described below stays on your machine or goes to the campus network service you are signing in to.

## Personal information the app handles

| Data | Why | Where it goes | Stored on disk |
| --- | --- | --- | --- |
| Account name and password | To sign in to the campus network at your request | The SRun portal configured for the app (by default `https://auth.tsinghua.edu.cn`) | Account name in `core.json`; password only in `credential.bin` when you tick *Remember password* |
| Session data returned by the portal: account name, online status, assigned IPv4/IPv6 address, traffic counters, list of the account's online devices | To show the status page | Nowhere; displayed only | Kept in memory only |
| Local network data: the machine's IPv4/IPv6 addresses, link type and campus Wi-Fi name | To show the current address and decide whether the campus portal is reachable | Nowhere; the campus Wi-Fi name and address may appear in the local log | Only in the local log, if logged |
| Device descriptors sent with a login: operating system family (`Windows`, `Linux`, `MacOS`, `AndroidOS`) and firmware chassis class (`Laptop`, `Desktop`, `Tablet`, …) | The portal uses them to label this machine in the account's device list | The SRun portal, with the login request | No |
| Diagnostics: account name, addresses, portal responses, errors and settings | Troubleshooting on your own machine | Nowhere; written to local files only | `core.log` and `crash.log` |

The app never reads your computer name, serial number, hardware identifiers, location or files other than its own state and the network and firmware information listed above.

## Credential protection

The password is stored only when you tick *Remember password* and click **Apply**. It is sealed in `credential.bin` with ChaCha20-Poly1305 under a random 32-byte key in `key.bin`; the key is not derived from the machine identity, and each save uses a fresh nonce. On Windows both files live in `%ProgramData%\thunet`, whose directory ACL is restricted to the `NT SERVICE\thunet` service account, `SYSTEM` and Administrators; on Linux they live in `/var/lib/thunet`, mode `0700`, owned by the service account. The per-user window never opens either file: it sends the credentials to the local background core over a local named pipe or Unix socket and receives back only the account name and whether a password is stored.

The password is never written to `config.json` or `core.json`, never shown again by the window, and never passed on a command line. It is transmitted only to the configured SRun portal as part of the login request. An administrator or root can read the key or the core's memory, and a full-disk image that includes `key.bin` can be decrypted; the project's threat model and the shared-machine design are documented in the [README](README.md#13-shared-machines-the-multi-user-design).

## Network requests and recipients

The app contacts only the following hosts:

- **The campus SRun portal**, by default `https://auth.tsinghua.edu.cn` (the legacy `auth4.tsinghua.edu.cn` is migrated on first start). Requests are `get_challenge`, `srun_portal` (login and logout) and `rad_user_info` (session status and the keepalive poll). A login sends the account name, the password as an MD5 digest plus the SRun-obfuscated `info` field, the machine's address on the campus link, the access controller id, the operating system family and the chassis class. The portal answers with the session state, account name, addresses, traffic counters and the account's online-device list. A logout sends the account name and address. The status poll every 10–15 seconds sends no credentials.
- **Captive-portal detection endpoints**, as plain HTTP GET requests without credentials: `connect.rom.miui.com/generate_204`, `www.msftconnecttest.com/connecttest.txt`, `www.baidu.com`, `ipv6.baidu.com`, `www.taobao.com`, `www.tsinghua.edu.cn`, and `login.tsinghua.edu.cn` for reading the `ac_id` of the current link. These requests only determine whether the network is intercepted by a campus portal; like any HTTP request, the hosts see the source address.
- **Tsinghua's self-service portal** at `https://usereg.tsinghua.edu.cn/`, only when you click the self-service link. It opens in your system browser, not inside the app, and the app sends nothing to it.

There are no other network requests. The project uses no third-party processors, advertising networks, analytics providers or crash-reporting services.

## Consent and control

The app does not sign in on its own until you provide credentials and ask it to. Credentials are sent to the portal only when you click **Apply** (with *Remember password* or an immediate connect) or **Connect**, or when you have turned on *Connect on startup* or *Stay online* and the core signs in or reconnects on that basis. *Remember password* is off unless you tick it; unticking it and clicking **Apply** deletes `credential.bin` without logging the current session out. **Disconnect** asks the portal to end the session. The privacy button on the status page masks the account name and addresses on screen, including the addresses in the online-device list; it changes only what is displayed and leaves storage and network traffic unchanged.

## Local storage, retention and deletion

| File | Platform | Contents |
| --- | --- | --- |
| `%ProgramData%\thunet\core.json` | Windows (machine, service-only ACL) | Account name, portal host, `https`/`ac_id`/`ip` overrides, *Connect on startup* and *Stay online* switches, reconnect delay, whether to load the sealed credential; no password |
| `%ProgramData%\thunet\credential.bin` | Windows (machine, service-only ACL) | Sealed account and password; present only when *Remember password* is ticked |
| `%ProgramData%\thunet\key.bin` | Windows (machine, service-only ACL) | Random 32-byte data key that unseals `credential.bin` |
| `%ProgramData%\thunet\core.log` | Windows (machine, service-only ACL) | Local diagnostics from the background core |
| `%APPDATA%\thunet\config.json` | Windows (per user) | Language, log level, theme, privacy mask, start-minimised |
| `%APPDATA%\thunet\crash.log` | Windows (per user) | Appended only when the window panics |
| `/var/lib/thunet/` | Linux (systemd service state directory) | Same machine files as above |
| `$XDG_CONFIG_HOME/thunet/` (usually `~/.config/thunet/`) | Linux (per user) | Same per-user files as above |
| App-private storage | Android | Same files as above |

All of this data stays on your machine and is kept until you delete it; nothing is uploaded or backed up by the app. `core.log` is deleted and restarted when it exceeds 1 MiB. A real uninstall removes the machine directory with `core.json`, `credential.bin`, `key.bin` and `core.log`; on Windows the per-user `%APPDATA%\thunet` directory is left in place, and on Linux `~/.config/thunet` is left in place, so delete it yourself for a clean slate. Unticking *Remember password* and clicking **Apply** deletes `credential.bin`, and deleting the machine directory (`%ProgramData%\thunet`, `/var/lib/thunet`) removes the account and the sealed credential. Upgrades and reinstalls keep the machine directory. On Android, uninstalling the app removes its private storage.

## Security

Credentials are stored encrypted with modern authenticated encryption and protected by the directory permissions described above. Communication with the campus portal uses HTTPS by default. The local control channel between the window and the background core is a named pipe or Unix socket that is not reachable from the network and checks the peer's identity.

## Changes to this policy

Changes are published in this file in the [thunet repository](https://github.com/yjmthu/thunet); the date at the top is updated when the policy changes.

## Contact

Questions about this policy or the app's data handling can be filed at [github.com/yjmthu/thunet/issues](https://github.com/yjmthu/thunet/issues).
