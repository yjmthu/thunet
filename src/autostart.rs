//! Autostart registration.
//!
//! Two things are registered: a **machine-wide service** that owns the network
//! session (`thunet core --machine`), and a **per-user tray** entry. The core
//! needs no display, so it can start before anybody logs in; the tray starts
//! with the user's desktop.
//!
//! Both platforms use the same mental model: the core is `thunet.service` on
//! Linux and the `thunet` service on Windows, while the frontend is the XDG
//! autostart file / a per-user Task Scheduler logon task
//! (`thunet-tray-<user>`).
//!
//! Service registration, the start type and start/stop need administrator
//! rights on both platforms; the tray entry is always per user and never needs
//! elevation.

// Android has no service manager and no tray: its window reaches only the two
// `*_registered` queries, so the service half of this module - and the stubs
// that stand in for it - is compiled there but never called.
#![cfg_attr(target_os = "android", allow(dead_code))]

use std::path::{Path, PathBuf};

/// How much of the app starts with the system.
///
/// There are two entries (tray and background core). The tray never starts a
/// core by itself, so "tray only" is not offered: it would put an icon on
/// screen whose only message is "service not running".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
  /// Nothing starts automatically.
  Off,
  /// Only `thunet core`: the session is kept alive without a tray icon.
  Core,
  /// Core and tray.
  All,
}

/// What `thunet service <action>` does. The names follow systemd, the Windows
/// side maps them onto Task Scheduler commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ServiceAction {
  /// Register the unit / task without starting anything.
  Install,
  /// Remove the registration: the service, plus the tray logon task on Windows.
  Uninstall,
  /// Start automatically from now on.
  Enable,
  /// Stop starting automatically (a running core keeps running).
  Disable,
  Start,
  Stop,
  Restart,
  /// Print what the platform's service manager says.
  Status,
}

impl ServiceAction {
  /// The word the CLI takes for this action.
  ///
  /// Public because `main` repeats it in the "run this as root instead" hint:
  /// the elevated copy is started with exactly `--machine service <name>`.
  pub fn name(self) -> &'static str {
    match self {
      Self::Install => "install",
      Self::Uninstall => "uninstall",
      Self::Enable => "enable",
      Self::Disable => "disable",
      Self::Start => "start",
      Self::Stop => "stop",
      Self::Restart => "restart",
      Self::Status => "status",
    }
  }
}

/// Whether `thunet service <action>` must refuse in a portable process.
///
/// Portable mode has no machine service: the core is a thread of the window
/// (or, after `service start`, a process of its own). Only `install` and
/// `uninstall` are refused: they are about the *machine* service, and running
/// them here would register this very executable as the machine core while the
/// user is looking at their own portable setup. The other verbs have a portable
/// meaning - `status`, `enable` and `disable` address the window's login entry,
/// `start` runs a headless core, `stop` ends it - and are handled in
/// `desktop::portable_service`.
///
/// Apply this to `service` only. `service-admin` follows the same rule, but its
/// callers (the elevated helper and the Windows installer) say `--machine`
/// explicitly: neither may inherit the mode of whatever started it, and
/// `--machine` is the one way to say "machine semantics" regardless.
pub fn service_refused_in_portable(action: ServiceAction) -> bool {
  matches!(action, ServiceAction::Install | ServiceAction::Uninstall)
}

#[cfg(test)]
mod portable_service {
  use super::{ServiceAction, service_refused_in_portable};

  /// Only the two verbs that write the machine registration are refused; the
  /// window's own login entry, the headless core and its stop all have a
  /// portable meaning. Pinned as a whole list so a new verb cannot slip
  /// through.
  #[test]
  fn portable_refuses_only_the_machine_registration_verbs() {
    let refused: Vec<bool> = [
      ServiceAction::Install,
      ServiceAction::Uninstall,
      ServiceAction::Enable,
      ServiceAction::Disable,
      ServiceAction::Start,
      ServiceAction::Stop,
      ServiceAction::Restart,
      ServiceAction::Status,
    ]
    .into_iter()
    .map(service_refused_in_portable)
    .collect();
    assert_eq!(
      refused,
      vec![true, true, false, false, false, false, false, false]
    );
  }
}

/// Quote an argument that a space would otherwise split.
///
/// Both consumers join the arguments into one command line with spaces - the
/// Windows task XML and the `Exec=` line of the XDG entry - and neither quotes
/// them, so a state directory under a path with spaces has to carry its own.
fn quoted(arg: &str) -> String {
  if arg.contains(' ') {
    format!("\"{arg}\"")
  } else {
    arg.to_string()
  }
}

#[derive(Clone)]
pub struct Autostart {
  exe: PathBuf,
  minimized: bool,
  /// Set for a portable window: the entry has to name the state directory, or
  /// the copy it starts would read the machine configuration instead.
  state_dir: Option<PathBuf>,
}

/// What `thunet login` says about autostart, and how to turn it on.
#[cfg(not(target_os = "android"))]
pub struct LoginStatus {
  pub enabled: bool,
  /// The entry that does the starting: `thunet.service` on Linux, the service
  /// on Windows, or the window's own login entry in portable mode.
  pub entry: String,
  /// One line naming the command or setting that turns it on.
  pub hint: String,
}

impl Autostart {
  /// `None` when the running executable path cannot be determined.
  pub fn new(minimized: bool) -> Option<Self> {
    Some(Self {
      exe: crate::exe_path()?,
      minimized,
      state_dir: None,
    })
  }

  /// The login entry of a portable window: same executable, plus the state
  /// directory it was started with.
  pub fn portable(minimized: bool, state_dir: PathBuf) -> Option<Self> {
    Some(Self {
      exe: crate::exe_path()?,
      minimized,
      state_dir: Some(state_dir),
    })
  }

  /// Is this the entry of a portable window?
  pub fn is_portable(&self) -> bool {
    self.state_dir.is_some()
  }

  fn args(&self) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(dir) = &self.state_dir {
      args.push("--state-dir".to_string());
      args.push(quoted(&dir.to_string_lossy()));
    }
    if self.minimized {
      args.push("--minimized".to_string());
    }
    args
  }

  /// Which entries are registered right now.
  ///
  /// Derived from the OS, never cached in `config.json`: deleting a task or a
  /// unit by hand is reflected immediately, and there is no second source of
  /// truth to drift.
  pub fn mode(&self) -> Mode {
    // What starts at boot decides, not what is merely registered. A tray entry
    // on its own (a hand-made task, or one left over from an installation that
    // was removed) must not make the page claim "service + tray" while nothing
    // starts the core.
    if !imp::core_starts_at_boot() {
      return Mode::Off;
    }
    if imp::tray_registered(self) {
      Mode::All
    } else {
      Mode::Core
    }
  }

  pub fn set_mode(&self, mode: Mode) -> Result<(), String> {
    // The core half goes first: on Windows it may raise a UAC prompt, and
    // cancelling that must leave the settings exactly as they were.
    // Enabling or disabling the tray alone never needs elevation once the
    // machine service is already in the requested state.
    match mode {
      Mode::Off => {
        imp::disable_core()?;
        imp::disable_tray(self)
      }
      Mode::Core => {
        if !imp::core_starts_at_boot() {
          imp::enable_core(self)?;
        }
        imp::disable_tray(self)
      }
      Mode::All => {
        if !imp::core_starts_at_boot() {
          imp::enable_core(self)?;
        }
        imp::enable_tray(self)
      }
    }
  }

  /// Rewrite the tray entry after its command line changed (`--minimized`).
  ///
  /// The core entry never carries that flag, so this deliberately leaves it
  /// alone — on Windows touching it would mean a UAC prompt for a checkbox.
  pub fn refresh_tray(&self) -> Result<(), String> {
    imp::refresh_tray(self)
  }

  /// Is the login entry that starts this window registered?
  ///
  /// A portable window has no core service, so this is its whole autostart
  /// state: [`Self::mode`] would always answer `Off` for it.
  pub fn tray_enabled(&self) -> bool {
    imp::tray_registered(self)
  }

  /// What `thunet login` reports about starting by itself.
  ///
  /// Machine mode has a background core, so the answer is the service's start
  /// type; a portable window has no service, so its own login entry is the
  /// whole answer. The hint exists because this line is printed by the one
  /// command a new user runs first, and "disabled" alone leaves them stuck.
  #[cfg(not(target_os = "android"))]
  pub fn login_status(&self) -> LoginStatus {
    imp::login_status(self)
  }

  /// Register or remove the login entry that starts this window.
  ///
  /// Only the window half: a portable run has no service to register. Both
  /// platforms write a per-user entry, so nothing here needs elevation.
  pub fn set_tray(&self, on: bool) -> Result<(), String> {
    if on {
      imp::enable_tray(self)
    } else {
      imp::disable_tray(self)
    }
  }

  /// Install the service entry the CLI drives, if it is missing, so
  /// `thunet service start|stop|status` also works on a portable install.
  ///
  /// `Ok(true)` means an entry was written. Windows has nothing to prepare —
  /// registering the service *is* the install — and reports `false`.
  pub fn prepare_service(&self) -> Result<bool, String> {
    imp::prepare_service(self)
  }

  /// Bring the core back after an upgrade, in the state the user left it in.
  ///
  /// The installer stops the core before replacing the binary, and records
  /// whether it was running (the machine-wide quit does that); this is what
  /// starts the new build again, and only then. A core that was running comes back, one
  /// that was stopped stays stopped, and the start type / autostart setting is
  /// not consulted.
  pub fn resume_after_update() -> Result<(), String> {
    imp::resume_after_update()
  }

  /// `thunet service <action>`: run it and return the line to print.
  pub fn service(action: ServiceAction, minimized: bool) -> Result<String, String> {
    let me = Autostart::new(minimized).ok_or("cannot determine the executable path")?;
    imp::service(action, &me)
  }
}

/// Whether the platform's service manager starts the background core at boot.
///
/// This asks the OS, so it describes the machine's service whatever process
/// asks. A portable core is a thread of its window and never starts on its own,
/// which is why the core reports this as `false` rather than calling here (see
/// `core::core_info`).
pub fn core_starts_at_boot() -> bool {
  imp::core_starts_at_boot()
}

/// Perform one service operation that needs administrator rights.
///
/// This is what the elevated copy of the executable runs
/// (`thunet service-admin <action>`); it must not ask for elevation again, or
/// the prompt would never end.
pub fn service_admin(action: ServiceAction) -> Result<(), String> {
  // The elevated helper has no console, and an installer looks at its exit
  // code alone: a failure has to leave a reason in the log the service writes.
  // The machine directory is used rather than the user one because the MSI
  // runs this as SYSTEM (`Impersonate="no"`), whose `%APPDATA%` is the system
  // profile — a log nobody can find.
  #[cfg(windows)]
  crate::diag::set_file(crate::config::machine_dir().join("core.log"));
  let me = Autostart::new(false).ok_or("cannot determine the executable path")?;
  imp::service_direct(action, &me).map(|_| ())
}

/// Delete the machine state directory after a real uninstall.
///
/// The MSI runs this only when it removes the product (`REMOVE="ALL"` without
/// `UPGRADINGPRODUCTCODE`), never for an upgrade, a repair or a reinstall: the
/// sealed credential and `key.bin` are machine state, so they must not outlive
/// the package. The per-user directory (window preferences, no secret) is left
/// alone.
pub fn purge_machine_state() -> Result<(), String> {
  // A real uninstall deletes the service before this runs (`RemoveCoreService`
  // is sequenced ahead of `PurgeMachineState`, and both are conditioned on
  // `REMOVE="ALL"`). If the service is still registered, this call is an
  // upgrade or a mistake: the sealed credential and the key matter more than a
  // tidy directory, so refuse instead of deleting them.
  if core_managed() {
    crate::diag::line("service-purge: refused, the core service is still registered");
    return Ok(());
  }
  imp::purge_machine_state()
}

/// Is the core registered with the OS as something that starts on its own?
///
/// A registered core belongs to systemd / Task Scheduler, so the tray must ask
/// the manager to start it instead of spawning a second, unmanaged copy.
pub fn core_managed() -> bool {
  imp::core_registered()
}

/// Stop the core as the first half of a machine-wide quit.
///
/// An installer closes every window and then has to replace the executable the
/// core is running, so the same command does both - and records whether the
/// core was running, because the answer only exists before the stop. The
/// matching half, `service-restore`, starts it again only when it was.
pub fn stop_for_update() -> Result<(), String> {
  imp::stop_for_update()
}

/// How long a core state remembered by the installer stays meaningful.
///
/// The stop and its resume are one transaction, so the same ten minutes the
/// window record uses covers a slow install and still expires a marker whose
/// install never reached its resume step.
const MARKER_MAX_AGE_MS: u128 = 600_000;

/// Whether a remembered core state belongs to an install still in progress.
fn marker_is_fresh(at: Option<u128>, now: u128) -> bool {
  at.is_some_and(|at| at > 0 && now.saturating_sub(at) <= MARKER_MAX_AGE_MS)
}

/// Where the machine-wide quit records whether the core was running.
///
/// `/run` on Linux, next to the quit record: the marker lives for one dpkg
/// transaction, so a machine that never finishes the install forgets it at the
/// next boot instead of starting a core nobody asked for. Windows keeps it in
/// the machine directory, which an uninstall deletes together with the sealed
/// credential.
fn marker_path() -> PathBuf {
  #[cfg(target_os = "linux")]
  {
    PathBuf::from("/run/thunet-core-was-running")
  }
  #[cfg(not(target_os = "linux"))]
  {
    crate::config::machine_dir().join("core-was-running")
  }
}

/// Record the state the core was in when the installer stopped it.
fn write_running_marker(was_running: bool) -> Result<(), String> {
  write_running_marker_at(&marker_path(), was_running, now_ms())
}

/// [`write_running_marker`] on an explicit path and clock, so it is testable.
fn write_running_marker_at(path: &Path, was_running: bool, now: u128) -> Result<(), String> {
  if !was_running {
    // Write-only on purpose: an upgrade runs the quit step twice - the new
    // package's sequence, then the removed package's - and the second run finds
    // the core already stopped. Deleting here would erase the first run's
    // answer to "was it running", and the core would never come back.
    // `take_running_marker` deletes what it reads, and `marker_is_fresh` drops
    // anything an aborted install left behind, so this side never cleans up.
    return Ok(());
  }
  std::fs::write(path, now.to_string()).map_err(|e| format!("{}: {e}", path.display()))
}

/// Read the marker and delete it: it answers exactly one install.
///
/// A stale one belongs to an install that never reached its resume step, and
/// starting a core because of it would be a surprise, so it counts as absent.
fn take_running_marker() -> bool {
  take_running_marker_at(&marker_path(), now_ms())
}

/// [`take_running_marker`] on an explicit path and clock, so it is testable.
fn take_running_marker_at(path: &Path, now: u128) -> bool {
  let at = std::fs::read_to_string(path)
    .ok()
    .and_then(|text| text.trim().parse::<u128>().ok());
  let fresh = marker_is_fresh(at, now);
  let _ = std::fs::remove_file(path);
  fresh
}

fn now_ms() -> u128 {
  std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |d| d.as_millis())
}

#[cfg(test)]
mod portable_entry {
  use super::{Autostart, quoted};
  use std::path::PathBuf;

  fn entry(minimized: bool, state_dir: Option<&str>) -> Autostart {
    Autostart {
      exe: PathBuf::from("/opt/thunet"),
      minimized,
      state_dir: state_dir.map(PathBuf::from),
    }
  }

  /// The autostarted copy has to read the same state directory, or it would
  /// start against the machine config instead.
  #[test]
  fn a_portable_entry_names_its_state_directory() {
    assert_eq!(
      entry(true, Some("/opt/thunet/state")).args(),
      ["--state-dir", "/opt/thunet/state", "--minimized"]
    );
    assert_eq!(
      entry(false, Some("/opt/thunet/state")).args(),
      ["--state-dir", "/opt/thunet/state"]
    );
    assert!(entry(false, Some("/opt/thunet/state")).is_portable());
  }

  /// A machine entry keeps the command line it always had.
  #[test]
  fn a_machine_entry_carries_only_the_minimized_flag() {
    assert_eq!(entry(true, None).args(), ["--minimized"]);
    assert!(entry(false, None).args().is_empty());
    assert!(!entry(false, None).is_portable());
  }

  /// Both consumers join the arguments with spaces, so a directory with one
  /// has to arrive quoted.
  #[test]
  fn a_state_directory_with_spaces_stays_one_argument() {
    let args = entry(false, Some("/home/alice/My Apps/state")).args();
    assert_eq!(args[1], "\"/home/alice/My Apps/state\"");
    assert_eq!(quoted("/tmp/state"), "/tmp/state");
  }
}

#[cfg(test)]
mod remembered_core {
  use super::{marker_is_fresh, take_running_marker_at, write_running_marker_at};

  const NOW: u128 = 1_700_000_000_000;

  /// A path no other test and no running install touches.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("thunet-marker-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
  }

  #[test]
  fn a_marker_from_the_current_install_counts() {
    assert!(marker_is_fresh(Some(NOW - 1_000), NOW));
    assert!(marker_is_fresh(Some(NOW), NOW));
  }

  #[test]
  fn a_marker_from_a_finished_install_does_not() {
    assert!(!marker_is_fresh(Some(NOW - 600_001), NOW));
    // Exactly ten minutes is still the same install.
    assert!(marker_is_fresh(Some(NOW - 600_000), NOW));
  }

  #[test]
  fn a_missing_or_unreadable_marker_does_not() {
    assert!(!marker_is_fresh(None, NOW));
    // `0` is what an empty or garbled file parses to.
    assert!(!marker_is_fresh(Some(0), NOW));
  }

  #[test]
  fn a_clock_that_went_backwards_keeps_the_marker() {
    // Better to resume a core than to drop the state because NTP moved the
    // clock: a marker dated in the future is still this install's.
    assert!(marker_is_fresh(Some(NOW + 60_000), NOW));
  }

  #[test]
  fn a_marker_is_written_and_taken_exactly_once() {
    let path = scratch("once");
    write_running_marker_at(&path, true, NOW).expect("write");
    assert!(path.exists());
    assert!(take_running_marker_at(&path, NOW + 1_000));
    assert!(!path.exists(), "the marker is consumed");
    assert!(!take_running_marker_at(&path, NOW + 1_000));
  }

  #[test]
  fn a_second_stop_keeps_the_answer_the_first_one_gave() {
    let path = scratch("stopped");
    write_running_marker_at(&path, true, NOW).expect("write");
    // An upgrade runs the quit step twice; the second run finds the core
    // already stopped and must leave the first run's answer in place.
    write_running_marker_at(&path, false, NOW + 1_000).expect("keep");
    assert!(path.exists(), "a stop that found nothing reports nothing");
    assert!(take_running_marker_at(&path, NOW + 1_000));
  }

  #[test]
  fn a_marker_nobody_wrote_is_simply_absent() {
    let path = scratch("absent");
    assert!(!take_running_marker_at(&path, NOW));
    // Reporting that nothing was running is not an error either.
    write_running_marker_at(&path, false, NOW).expect("nothing to write");
    assert!(!path.exists());
  }
}

/// Task names from `schtasks /Query /FO CSV /NH`, filtered by prefix.
///
/// `schtasks` puts the task path in the first CSV field (`\thunet-tray-alice`),
/// quotes every field, and escapes a quote inside a field by doubling it. Only
/// that first field is read, so a localized header, extra columns or a changed
/// column order cannot change the answer. Kept free of `cfg` so the parsing is
/// testable on any host.
#[cfg_attr(not(windows), allow(dead_code))]
fn tray_task_names_from_csv(text: &str, prefix: &str) -> Vec<String> {
  let mut names = Vec::new();
  for line in text.lines() {
    let chars: Vec<char> = line.chars().collect();
    if chars.first() != Some(&'"') {
      continue;
    }
    let mut name = String::new();
    let mut i = 1;
    while i < chars.len() {
      if chars[i] == '"' {
        // `""` inside a quoted field is one quote character.
        if chars.get(i + 1) == Some(&'"') {
          name.push('"');
          i += 2;
          continue;
        }
        break; // end of the first field
      }
      name.push(chars[i]);
      i += 1;
    }
    // The path is `\thunet-tray-alice`: the separator is not part of the name.
    let bare = name.trim_start_matches('\\');
    if bare.starts_with(prefix) {
      names.push(bare.to_string());
    }
  }
  names
}

#[cfg(test)]
mod tray_tasks {
  use super::tray_task_names_from_csv;

  /// `schtasks /Query /FO CSV /NH` writes one quoted row per task.
  #[test]
  fn tray_tasks_are_picked_out_of_the_task_list() {
    let csv = concat!(
      "\"\\Microsoft\\Windows\\Defrag\\ScheduledDefrag\",\"N/A\",\"Ready\",\"N/A\"\r\n",
      "\"\\thunet-tray-alice\",\"N/A\",\"Ready\",\"N/A\"\r\n",
      "\"\\thunet-tray-bob\",\"N/A\",\"Disabled\",\"N/A\"\r\n",
      // The core service is not a task here; it must not be touched.
      "\"\\thunet\",\"N/A\",\"Running\",\"N/A\"\r\n",
    );
    assert_eq!(
      tray_task_names_from_csv(csv, "thunet-tray-"),
      vec![
        "thunet-tray-alice".to_string(),
        "thunet-tray-bob".to_string()
      ]
    );
  }

  #[test]
  fn an_empty_or_unrelated_list_deletes_nothing() {
    assert!(tray_task_names_from_csv("", "thunet-tray-").is_empty());
    assert!(
      tray_task_names_from_csv("\"\\thunet\",\"N/A\"\r\n", "thunet-tray-").is_empty(),
      "the core service and other programs' tasks are left alone"
    );
    // A task inside a folder is not one of ours.
    assert!(
      tray_task_names_from_csv("\"\\Thunet\\thunet-tray-alice\"\r\n", "thunet-tray-").is_empty()
    );
  }
}

#[cfg(windows)]
mod imp {
  use std::os::windows::process::CommandExt as _;
  use std::path::Path;
  use std::time::{Duration, Instant};

  use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, WAIT_OBJECT_0};
  use windows_sys::Win32::System::Services::{
    ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, ControlService,
    CreateServiceW, DeleteService, OpenSCManagerW, OpenServiceW, QUERY_SERVICE_CONFIGW,
    QueryServiceConfigW, QueryServiceStatusEx, SC_ACTION, SC_ACTION_RESTART, SC_HANDLE,
    SC_MANAGER_CONNECT, SC_MANAGER_CREATE_SERVICE, SC_STATUS_PROCESS_INFO, SERVICE_ALL_ACCESS,
    SERVICE_AUTO_START, SERVICE_CHANGE_CONFIG, SERVICE_CONFIG_DESCRIPTION,
    SERVICE_CONFIG_FAILURE_ACTIONS, SERVICE_CONFIG_SERVICE_SID_INFO, SERVICE_CONTROL_STOP,
    SERVICE_DEMAND_START, SERVICE_DESCRIPTIONW, SERVICE_FAILURE_ACTIONSW, SERVICE_NO_CHANGE,
    SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_SID_INFO,
    SERVICE_SID_TYPE_UNRESTRICTED, SERVICE_START, SERVICE_START_PENDING, SERVICE_STATUS,
    SERVICE_STATUS_PROCESS, SERVICE_STOP, SERVICE_STOP_PENDING, SERVICE_STOPPED,
    SERVICE_WIN32_OWN_PROCESS, SetServiceObjectSecurity, StartServiceW,
  };
  use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};

  use super::{Autostart, LoginStatus, ServiceAction, take_running_marker, write_running_marker};

  /// Service Control Manager key of the background core. The same name as the
  /// Linux unit (`thunet.service`), so the mental model is identical on both
  /// platforms: `thunet` *is* the service, `thunet-tray-<user>` is the frontend.
  const CORE_SERVICE: &str = "thunet";
  /// Shown by the Services snap-in and nested under the process row in Task
  /// Manager. The image's own description cannot differ per half - both halves
  /// are the same exe - so this is what names the service.
  const SERVICE_DISPLAY: &str = "THUnet Background Service";
  /// Virtual service account. It has no profile and no interactive logon; the
  /// machine state directory is the only place it can write.
  const SERVICE_ACCOUNT: &str = r"NT SERVICE\thunet";

  /// Base service DACL. Interactive users may only query status; starting,
  /// stopping and reconfiguring stay administrator-only. The service SID is
  /// appended at install time.
  const SERVICE_SDDL: &str = concat!(
    "D:(A;;CCLCSWRPWPDTLOCRRC;;;SY)",
    "(A;;CCDCLCSWRPWPDTLOCRSDRCWDWO;;;BA)",
    "(A;;CCLCSWLOCRRC;;;IU)",
    "(A;;CCLCSWLOCRRC;;;SU)"
  );

  /// The tray task is per user: `thunet-tray-<USERNAME>`. A fixed name would
  /// let one user's `/Create /F` overwrite another user's entry.

  /// Never flash a console window: this binary uses the GUI subsystem.
  const CREATE_NO_WINDOW: u32 = 0x0800_0000;

  const SERVICE_ERROR_NORMAL: u32 = 0x0000_0001;
  /// Standard access right `DELETE`, needed by `DeleteService`.
  const DELETE: u32 = 0x0001_0000;
  /// Standard access right `SYNCHRONIZE` (wait for the process to end).
  const SYNCHRONIZE: u32 = 0x0010_0000;
  /// `ERROR_SERVICE_ALREADY_RUNNING` / `ERROR_SERVICE_NOT_ACTIVE`.
  const ALREADY_RUNNING: u32 = 1056;
  const NOT_ACTIVE: u32 = 1062;
  /// How long a start waits for `RUNNING` and a stop for the process to end.
  const START_WAIT: Duration = Duration::from_secs(10);
  const STOP_WAIT: Duration = Duration::from_secs(15);
  /// Poll interval while waiting on the SCM.
  const POLL: Duration = Duration::from_millis(100);

  fn tray_task_name(a: &Autostart) -> String {
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "user".into());
    let user = user.replace('\\', "_");
    if a.is_portable() {
      // A portable window keeps its own task: enabling it must not overwrite
      // the installed one, and the uninstall's prefix sweep must not delete it.
      format!("thunet-portable-{}-tray-{user}", crate::config::state_tag())
    } else {
      format!("thunet-tray-{user}")
    }
  }

  pub fn tray_registered(a: &Autostart) -> bool {
    task_exists(&tray_task_name(a))
  }

  /// The core is a service: the window asks the SCM to start it instead of
  /// spawning a second, unmanaged copy. This stays true when autostart is off
  /// but the service is still registered (start type `demand`) — the tray must
  /// not fight the SCM over who owns the process.
  pub fn core_registered() -> bool {
    let Some(service) = service_open(SERVICE_QUERY_STATUS) else {
      return false;
    };
    // SAFETY: the handle comes from OpenServiceW and is not used afterwards.
    unsafe {
      CloseServiceHandle(service);
    }
    true
  }

  /// Whether the SCM starts it at boot. This, not registration, is what the
  /// settings page shows.
  pub fn core_starts_at_boot() -> bool {
    let Some(service) = service_open(SERVICE_QUERY_CONFIG) else {
      return false;
    };
    let start = query_start_type(service);
    unsafe {
      CloseServiceHandle(service);
    }
    start == Some(SERVICE_AUTO_START)
  }

  pub fn login_status(a: &Autostart) -> LoginStatus {
    if a.is_portable() {
      return LoginStatus {
        enabled: tray_registered(a),
        entry: tray_task_name(a),
        hint: "turn it on with `Start this window at login` in the settings page: a portable \
               window has no service"
          .into(),
      };
    }
    LoginStatus {
      enabled: core_starts_at_boot(),
      entry: format!("{CORE_SERVICE} service"),
      hint: "turn it on with `thunet service enable` (asks for administrator rights)".into(),
    }
  }

  /// Whether the SCM holds a live core right now. Registration says nothing
  /// about this: a `demand` service whose core the user started by hand is a
  /// normal state, and the one an upgrade has to come back to.
  fn core_running() -> bool {
    let Some(service) = service_open(SERVICE_QUERY_STATUS) else {
      return false;
    };
    let state = query_state(service);
    unsafe {
      CloseServiceHandle(service);
    }
    state == Some(SERVICE_RUNNING)
  }

  pub fn enable_tray(a: &Autostart) -> Result<(), String> {
    register(&a.exe, &a.args(), &tray_task_name(a))
  }

  pub fn disable_tray(a: &Autostart) -> Result<(), String> {
    delete_task(&tray_task_name(a))
  }

  /// Rewrite the tray task after its command line changed (`--minimized`).
  /// The core entry has no such argument, so it is deliberately left alone.
  pub fn refresh_tray(a: &Autostart) -> Result<(), String> {
    let name = tray_task_name(a);
    if !task_exists(&name) {
      return Ok(());
    }
    register(&a.exe, &a.args(), &name)
  }

  /// Register the core as a boot-time service and keep it running.
  ///
  /// Creating or reconfiguring a service needs administrator rights, so an
  /// ordinary caller is replaced by an elevated copy of this executable.
  pub fn enable_core(a: &Autostart) -> Result<(), String> {
    if crate::elevate::is_elevated() {
      enable_direct(a)
    } else {
      elevate("enable")
    }
  }

  pub fn disable_core() -> Result<(), String> {
    if crate::elevate::is_elevated() {
      stop_starting_at_boot()
    } else {
      elevate("disable")
    }
  }

  pub fn prepare_service(_a: &Autostart) -> Result<bool, String> {
    // Nothing to prepare: `service install` (or switching autostart to a
    // service mode) is what registers it.
    Ok(false)
  }

  /// Start the core again after the installer replaced the binary, after
  /// making sure the registration points at the build that was just installed.
  ///
  /// Same rule as the Linux half: the state comes from the marker the quit step
  /// wrote, or - when that step could not stop a core it found running - from
  /// the core still being alive, which is the image that was just replaced. A
  /// core that was stopped is left alone, so an upgrade never resurrects a
  /// session the user turned off, whether or not it starts at boot.
  pub fn resume_after_update() -> Result<(), String> {
    if crate::elevate::is_elevated()
      && let Some(me) = Autostart::new(false)
    {
      sync_image_path(&me)?;
      // An upgrade keeps `%ProgramData%\thunet`, so a previous install's DACL
      // on `key.bin` and `credential.bin` survives it and the new core can read
      // `config.json` but not the key. Re-apply the service-only ACL to the
      // whole tree, not just to the directory. A first install has no directory
      // yet - the service creates it - and `icacls` on a missing path fails, so
      // that case has nothing to secure and must not fail the restore.
      if crate::config::machine_dir().is_dir() {
        harden_machine_dir(Some(SERVICE_ACCOUNT))?;
      }
    }
    if !take_running_marker() && !core_running() {
      return Ok(());
    }
    if !core_registered() {
      // Unregistered between the quit and here: nothing to start.
      return Ok(());
    }
    if core_running() {
      // Still up, so the image it runs is the one that was just replaced.
      stop()?;
    }
    start()
  }

  /// Remove `%ProgramData%\thunet` and everything in it. The installer stops
  /// and deletes the service before this runs, so no file is held open.
  pub fn purge_machine_state() -> Result<(), String> {
    let dir = crate::config::machine_dir();
    match std::fs::remove_dir_all(&dir) {
      Ok(()) => Ok(()),
      Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
      Err(e) => Err(format!("{}: {e}", dir.display())),
    }
  }

  /// `thunet service <action>`. The actions that change the registration ask
  /// for administrator rights once; start/stop/status do not need them.
  pub fn service(action: ServiceAction, a: &Autostart) -> Result<String, String> {
    if needs_admin(action) && !crate::elevate::is_elevated() {
      elevate(action_name(action))?;
      return Ok(already_done(action));
    }
    service_direct(action, a)
  }

  /// Stop the core for an install, recording whether it was running first.
  ///
  /// The marker is best effort - without it the resume leaves a stopped core
  /// alone - but a stop that fails must reach the installer, which turns it into
  /// an aborted install instead of replacing a mapped image.
  pub fn stop_for_update() -> Result<(), String> {
    if let Err(e) = write_running_marker(core_running()) {
      crate::diag::line(&format!("service: cannot record the core state: {e}"));
    }
    stop()
  }

  /// Start an elevated copy of this executable for one operation.
  ///
  /// `--machine`, not `--state-dir`: pkexec clears most of the environment, so
  /// the helper must not depend on inherited variables, and the machine
  /// directory is the platform default anyway. It also keeps the helper out of
  /// portable mode, where `service-admin` refuses to run (see the arm in
  /// `main::run`).
  fn elevate(action: &str) -> Result<(), String> {
    crate::elevate::run_as_admin(&["--machine", "service-admin", action])
  }

  /// The action performed by the elevated copy (`thunet service-admin …`).
  pub fn service_direct(action: ServiceAction, a: &Autostart) -> Result<String, String> {
    match action {
      ServiceAction::Install => {
        install(a)?;
        Ok("core registered as a service (start type demand)".into())
      }
      ServiceAction::Uninstall => {
        delete()?;
        // The tray logon task is the other registration this application
        // creates. The installer calls this action on uninstall, and a task
        // that outlives the package would point at a deleted executable.
        //
        // DO NOT DELETE THIS COMMENT. It records the behaviour that was wrong
        // so that a later failure on a real machine can be traced back to this
        // change instead of being re-discovered.
        //
        // Before: `delete_task(&tray_task_name(a))` only. `tray_task_name` is
        // built from `USERNAME`/`USERDOMAIN`, which name *the account this
        // process runs as*. That is correct for `thunet service uninstall`
        // started by the user (UAC elevates the same account, so the variables
        // still name that user) and wrong for the MSI: `RemoveCoreService` runs
        // `service-admin uninstall` deferred and unimpersonated, i.e. as SYSTEM,
        // so the name came out as `thunet-tray-SYSTEM` (or the machine account)
        // and the real `thunet-tray-<user>` task survived the uninstall. Nothing
        // reported an error, so the leftover only showed up at the next logon,
        // as a task launching a deleted executable.
        //
        // Now: every task whose name starts with `thunet-tray-` is deleted, so
        // the result does not depend on which account runs the uninstall. The
        // single-name delete is kept: it is idempotent, and it still works if
        // the enumeration below cannot run.
        let _ = delete_task(&tray_task_name(a));
        delete_all_tray_tasks()?;
        Ok("core service and tray autostart removed".into())
      }
      ServiceAction::Enable => {
        enable_direct(a)?;
        Ok("core starts with the machine".into())
      }
      ServiceAction::Disable => {
        stop_starting_at_boot()?;
        Ok("core no longer starts with the machine".into())
      }
      ServiceAction::Start => {
        // `Start` is also the first-use path on Windows: a fresh installation
        // has no service yet, and falling back to a user-run core would let it
        // own the machine endpoint while looking like the service.
        if service_open(SERVICE_QUERY_STATUS).is_none() {
          install(a)?;
        }
        start()?;
        Ok("core started".into())
      }
      ServiceAction::Stop => {
        // Succeeds when no service is registered: the installer stops the core
        // through `stop_for_update`, which calls this, and a machine that never
        // registered the service has nothing to stop. Only a registered service
        // that refuses to stop is an error, and the package turns that into an
        // aborted install.
        stop()?;
        Ok("core stopped".into())
      }
      ServiceAction::Restart => {
        let _ = stop();
        start()?;
        Ok("core restarted".into())
      }
      ServiceAction::Status => status_text(),
    }
  }

  fn needs_admin(action: ServiceAction) -> bool {
    matches!(
      action,
      ServiceAction::Install
        | ServiceAction::Uninstall
        | ServiceAction::Enable
        | ServiceAction::Disable
        | ServiceAction::Start
        | ServiceAction::Stop
        | ServiceAction::Restart
    )
  }

  /// Must match the clap value names, because the elevated copy is started
  /// with them.
  fn action_name(action: ServiceAction) -> &'static str {
    match action {
      ServiceAction::Install => "install",
      ServiceAction::Uninstall => "uninstall",
      ServiceAction::Enable => "enable",
      ServiceAction::Disable => "disable",
      ServiceAction::Start => "start",
      ServiceAction::Stop => "stop",
      ServiceAction::Restart => "restart",
      ServiceAction::Status => "status",
    }
  }

  /// What to report when the work happened in the elevated copy.
  fn already_done(action: ServiceAction) -> String {
    match action {
      ServiceAction::Install => "core registered as a service (start type demand)",
      ServiceAction::Uninstall => "core service and tray autostart removed",
      ServiceAction::Enable => "core starts with the machine",
      ServiceAction::Disable => "core no longer starts with the machine",
      ServiceAction::Start => "core started",
      ServiceAction::Stop => "core stopped",
      ServiceAction::Restart => "core restarted",
      ServiceAction::Status => "status",
    }
    .into()
  }

  fn enable_direct(a: &Autostart) -> Result<(), String> {
    // The service may already be registered (for example by a first click on
    // *Start*). Enabling autostart only needs the start type; re-running the
    // installer path here would rewrite the DACL and ACLs of a live service
    // for no reason.
    if service_open(SERVICE_QUERY_STATUS).is_none() {
      install(a)?;
    }
    set_start_type(SERVICE_AUTO_START)
  }

  fn stop_starting_at_boot() -> Result<(), String> {
    if service_open(SERVICE_QUERY_STATUS).is_none() {
      return Ok(());
    }
    set_start_type(SERVICE_DEMAND_START)
  }

  /// Create the service (start type `demand`, i.e. installed but not enabled).
  ///
  /// The binary line carries the state directory: the token the SCM uses has no
  /// profile of its own, so `%APPDATA%` there is the system profile. The
  /// settings and the sealed credential stay where the user's window writes
  /// them.
  fn install(a: &Autostart) -> Result<(), String> {
    ensure_machine_dir()?;
    // First close the directory to ordinary users. The service SID does not
    // exist yet on a clean install; it is added after creation. If that second
    // step fails, the service simply cannot read the secret (fail closed).
    harden_machine_dir(None)?;

    // Create or open the registration, then configure it through the handle.
    // Nothing here shells out to `sc.exe`: a console program started by this
    // GUI process inherits no console, so Windows gives it one, and the user
    // sees a black window flash on every click.
    let wanted = binary_path(a);
    let service = match service_open(SERVICE_ALL_ACCESS) {
      Some(existing) => {
        // The service may already exist but point at an older image; rewrite
        // the command line, not only on first creation.
        set_binary_path(existing, &wanted)?;
        existing
      }
      None => create_service(&wanted)?,
    };

    // The service SID is created with the service; grant it the service DACL,
    // then lock the state directory to that SID and Administrators.
    if let Err(e) = set_sid_type(service) {
      crate::diag::line(&format!("service: cannot unrestrict the service SID: {e}"));
    }
    if let Err(e) = set_service_dacl(service, &service_sddl()) {
      crate::diag::line(&format!("service: cannot set the service DACL: {e}"));
    }
    unsafe {
      CloseServiceHandle(service);
    }
    harden_machine_dir(Some(SERVICE_ACCOUNT))?;

    // Best effort: restart after a crash, and describe the service.
    if let Ok(service) = open_for_config() {
      if let Err(e) = set_failure_actions(service) {
        crate::diag::line(&format!("service: cannot set failure actions: {e}"));
      }
      if let Err(e) = set_description(
        service,
        "Keeps the THUNet portal session online, starting with the machine.",
      ) {
        crate::diag::line(&format!("service: cannot set the description: {e}"));
      }
      unsafe {
        CloseServiceHandle(service);
      }
    }
    Ok(())
  }

  /// Create the service with the start type `demand` (installed, not enabled).
  ///
  /// The binary line carries the state directory: the token the SCM uses has no
  /// profile of its own, so `%APPDATA%` there is the system profile. The
  /// settings and the sealed credential stay where the user's window writes
  /// them. The virtual account has no password and no profile.
  fn create_service(binary: &str) -> Result<SC_HANDLE, String> {
    let manager =
      open_manager(SC_MANAGER_CREATE_SERVICE).ok_or("cannot open the service manager")?;
    let name = wide(CORE_SERVICE);
    let display = wide(SERVICE_DISPLAY);
    let binary = wide(binary);
    let account = wide(SERVICE_ACCOUNT);
    // SAFETY: every string outlives the call; the returned handle is closed
    // below and by the caller.
    let service = unsafe {
      CreateServiceW(
        manager,
        name.as_ptr(),
        display.as_ptr(),
        SERVICE_ALL_ACCESS,
        SERVICE_WIN32_OWN_PROCESS,
        SERVICE_DEMAND_START,
        SERVICE_ERROR_NORMAL,
        binary.as_ptr(),
        std::ptr::null(),
        std::ptr::null_mut(),
        std::ptr::null(),
        account.as_ptr(),
        std::ptr::null(),
      )
    };
    let err = unsafe { GetLastError() };
    unsafe {
      CloseServiceHandle(manager);
    };
    if service.is_null() {
      return Err(format!(
        "cannot create the {CORE_SERVICE} service (error {err})"
      ));
    }
    Ok(service)
  }

  /// A handle allowed to change the configuration, the DACL and the optional
  /// settings of the registered service.
  ///
  /// `SERVICE_ALL_ACCESS` rather than just `SERVICE_CHANGE_CONFIG`:
  /// `ChangeServiceConfig2` answers `ERROR_ACCESS_DENIED` for the failure
  /// actions with only the change right, while the handle `CreateServiceW`
  /// returns (which always has full access) accepts them.
  fn open_for_config() -> Result<SC_HANDLE, String> {
    service_open(SERVICE_ALL_ACCESS)
      .ok_or_else(|| format!("cannot open the {CORE_SERVICE} service for changes"))
  }

  /// `sc config start= <type>` without `sc.exe`.
  fn set_start_type(start: u32) -> Result<(), String> {
    let service = open_for_config()?;
    // SAFETY: the handle is valid; a null binary path leaves the stored one.
    let ok = unsafe {
      ChangeServiceConfigW(
        service,
        SERVICE_NO_CHANGE,
        start,
        SERVICE_NO_CHANGE,
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null_mut(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
      )
    };
    let err = unsafe { GetLastError() };
    unsafe {
      CloseServiceHandle(service);
    }
    if ok != 0 {
      Ok(())
    } else {
      Err(format!("cannot change the start type (error {err})"))
    }
  }

  /// `sc config binPath=` without `sc.exe`.
  fn set_binary_path(service: SC_HANDLE, path: &str) -> Result<(), String> {
    let binary = wide(path);
    // The display name is rewritten too: an existing registration keeps what it
    // was created with, so a renamed product would otherwise keep the old
    // wording on every upgraded machine.
    let display = wide(SERVICE_DISPLAY);
    // SAFETY: the handle is valid and the strings outlive the call; every
    // other field keeps its stored value (SERVICE_NO_CHANGE).
    let ok = unsafe {
      ChangeServiceConfigW(
        service,
        SERVICE_NO_CHANGE,
        SERVICE_NO_CHANGE,
        SERVICE_NO_CHANGE,
        binary.as_ptr(),
        std::ptr::null(),
        std::ptr::null_mut(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        display.as_ptr(),
      )
    };
    let err = unsafe { GetLastError() };
    if ok != 0 {
      Ok(())
    } else {
      Err(format!("cannot set the service image path (error {err})"))
    }
  }

  /// `sc sidtype … unrestricted`: the virtual account gets its own SID instead
  /// of the process-wide service SID.
  fn set_sid_type(service: SC_HANDLE) -> Result<(), String> {
    let info = SERVICE_SID_INFO {
      dwServiceSidType: SERVICE_SID_TYPE_UNRESTRICTED,
    };
    change_config2(
      service,
      SERVICE_CONFIG_SERVICE_SID_INFO,
      &info as *const _ as *const std::ffi::c_void,
    )
  }

  /// Restart the core three times, five seconds apart, and reset the count
  /// after a day (`sc failure … restart/5000/…`).
  fn set_failure_actions(service: SC_HANDLE) -> Result<(), String> {
    let mut actions = [SC_ACTION {
      Type: SC_ACTION_RESTART,
      Delay: 5_000,
    }; 3];
    let info = SERVICE_FAILURE_ACTIONSW {
      dwResetPeriod: 86_400,
      lpRebootMsg: std::ptr::null_mut(),
      lpCommand: std::ptr::null_mut(),
      cActions: actions.len() as u32,
      lpsaActions: actions.as_mut_ptr(),
    };
    change_config2(
      service,
      SERVICE_CONFIG_FAILURE_ACTIONS,
      &info as *const _ as *const std::ffi::c_void,
    )
  }

  fn set_description(service: SC_HANDLE, text: &str) -> Result<(), String> {
    let mut text = wide(text);
    let info = SERVICE_DESCRIPTIONW {
      lpDescription: text.as_mut_ptr(),
    };
    change_config2(
      service,
      SERVICE_CONFIG_DESCRIPTION,
      &info as *const _ as *const std::ffi::c_void,
    )
  }

  fn change_config2(
    service: SC_HANDLE,
    level: u32,
    info: *const std::ffi::c_void,
  ) -> Result<(), String> {
    // SAFETY: the handle is valid and `info` points at the structure the level
    // asks for, which outlives the call.
    let ok = unsafe { ChangeServiceConfig2W(service, level, info) };
    let err = unsafe { GetLastError() };
    if ok != 0 {
      Ok(())
    } else {
      Err(format!("ChangeServiceConfig2 failed (error {err})"))
    }
  }

  /// `sc sdset`: apply the SDDL DACL to the service object itself.
  fn set_service_dacl(service: SC_HANDLE, sddl: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
      ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};

    let text = wide(sddl);
    let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
    // SAFETY: the SDDL string outlives the call; the descriptor is released
    // below.
    let ok = unsafe {
      ConvertStringSecurityDescriptorToSecurityDescriptorW(
        text.as_ptr(),
        SDDL_REVISION_1,
        &mut descriptor,
        std::ptr::null_mut(),
      )
    };
    if ok == 0 || descriptor.is_null() {
      let err = unsafe { GetLastError() };
      return Err(format!("cannot parse the service DACL (error {err})"));
    }
    // SAFETY: the handle and the descriptor are valid; the descriptor is freed
    // afterwards.
    let set = unsafe { SetServiceObjectSecurity(service, DACL_SECURITY_INFORMATION, descriptor) };
    let err = unsafe { GetLastError() };
    unsafe {
      LocalFree(descriptor as _);
    }
    if set != 0 {
      Ok(())
    } else {
      Err(format!("cannot set the service DACL (error {err})"))
    }
  }

  /// `%ProgramData%\thunet`, but never with `%ProgramData%`'s inherited
  /// `Users: read` ACE.
  fn ensure_machine_dir() -> Result<(), String> {
    let dir = crate::config::machine_dir();
    // `%ProgramData%` lets Users create folders; a user could have planted a
    // junction before the installer ran. Refuse to follow one.
    if let Ok(meta) = std::fs::symlink_metadata(&dir) {
      use std::os::windows::fs::MetadataExt as _;
      const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
      if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(format!(
          "{} is a reparse point; refusing to use it for machine state",
          dir.display()
        ));
      }
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(())
  }

  /// Give the machine state directory, and everything already in it, an
  /// explicit DACL for SYSTEM, administrators and the service account.
  ///
  /// Two passes on purpose. The first *replaces* the directory's DACL with
  /// inheritable grants; the second only *adds* plain grants to the tree. A
  /// replaced DACL on a **file** is what once left `key.bin` and
  /// `credential.bin` with no entries at all — inheritance flags are
  /// meaningless on a file, so icacls dropped the grants and the resulting
  /// empty DACL denied every account, SYSTEM included. The service then could
  /// not open the very credential it had sealed.
  fn harden_machine_dir(service: Option<&str>) -> Result<(), String> {
    let dir = crate::config::machine_dir();
    let mut dir_args = vec![
      "/inheritance:r".to_string(),
      "/grant:r".to_string(),
      "*S-1-5-18:(OI)(CI)F".to_string(),
      "*S-1-5-32-544:(OI)(CI)F".to_string(),
    ];
    let mut tree_args = vec![
      "/grant".to_string(),
      "*S-1-5-18:F".to_string(),
      "*S-1-5-32-544:F".to_string(),
    ];
    if let Some(name) = service {
      dir_args.push(format!("{name}:(OI)(CI)F"));
      tree_args.push(format!("{name}:F"));
    }
    // Only the tree pass recurses; the directory pass must not, or its
    // replace operation would reach the files again.
    let mut recursive = tree_args.clone();
    recursive.push("/T".to_string());

    let apply = |args: &[String]| {
      std::process::Command::new(system32("icacls.exe"))
        .arg(&dir)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("icacls: {e}"))
    };
    let ok = |args: &[String]| -> Result<bool, String> { Ok(apply(args)?.status.success()) };
    if ok(&dir_args)? && ok(&recursive)? {
      return Ok(());
    }

    // A previous install (or a service that ran as another account) may have
    // left files this administrator cannot open for WRITE_DAC. `icacls` then
    // stops at the first such file. Take ownership of the tree and retry; the
    // log is disposable, so drop it first if it is the stubborn one.
    let _ = std::fs::remove_file(dir.join("core.log"));
    let _ = std::process::Command::new(system32("takeown.exe"))
      .arg("/F")
      .arg(&dir)
      .arg("/R")
      .arg("/A")
      .arg("/D")
      .arg("Y")
      .creation_flags(CREATE_NO_WINDOW)
      .output();
    let dir_done = ok(&dir_args)?;
    let tree_done = ok(&recursive)?;
    if dir_done && tree_done {
      return Ok(());
    }
    let out = apply(&recursive)?;
    Err(format!(
      "cannot secure {}: {}",
      dir.display(),
      decode(&out.stderr).trim()
    ))
  }

  fn service_sddl() -> String {
    match service_sid() {
      Some(sid) => format!("{SERVICE_SDDL}(A;;GA;;;{sid})"),
      None => SERVICE_SDDL.to_string(),
    }
  }

  fn service_sid() -> Option<String> {
    // The account exists once the service does; resolving it needs no `sc
    // showsid`, which would be another console program to spawn (and whose
    // output format is localized).
    crate::ident::service_sid_strings().into_iter().next()
  }

  fn delete() -> Result<(), String> {
    if service_open(SERVICE_QUERY_STATUS).is_none() {
      return Ok(());
    }
    let _ = stop();
    let service = service_open(DELETE).ok_or("cannot open the service for deletion")?;
    // SAFETY: the handle comes from OpenServiceW and is closed below.
    let ok = unsafe { DeleteService(service) };
    let err = unsafe { GetLastError() };
    unsafe {
      CloseServiceHandle(service);
    }
    if ok != 0 {
      Ok(())
    } else {
      Err(format!("cannot delete the service (error {err})"))
    }
  }

  fn start() -> Result<(), String> {
    let Some(service) = service_open(SERVICE_START | SERVICE_QUERY_STATUS) else {
      return Err("the core service is not installed".into());
    };
    // SAFETY: the handle is valid and closed below.
    let ok = unsafe { StartServiceW(service, 0, std::ptr::null()) };
    let err = unsafe { GetLastError() };
    if ok == 0 && err != ALREADY_RUNNING {
      unsafe {
        CloseServiceHandle(service);
      }
      return Err(format!("cannot start the core service (error {err})"));
    }
    // The SCM starts the process asynchronously: returning the moment the
    // request is accepted would let the caller report "started" for a service
    // that is still coming up (or never does). Wait for RUNNING and leave the
    // rest to the endpoint check the window already does.
    let running = wait_until(START_WAIT, || query_state(service) == Some(SERVICE_RUNNING));
    unsafe {
      CloseServiceHandle(service);
    }
    if running {
      Ok(())
    } else {
      let e = format!(
        "the core service did not reach RUNNING within {} s",
        START_WAIT.as_secs()
      );
      crate::diag::line(&format!("service: {e}"));
      Err(e)
    }
  }

  fn stop() -> Result<(), String> {
    // "Not installed" is not a failure: a first install has nothing to stop,
    // and the MSI turns a failure here into an aborted install. A service that
    // exists but will not stop, on the other hand, must fail loudly — replacing
    // the binary under a running image is exactly how a half-upgraded machine
    // is left behind.
    let Some(service) = service_open(SERVICE_STOP | SERVICE_QUERY_STATUS) else {
      return Ok(());
    };
    // Remember the process before it goes away: the SCM reports STOPPED as soon
    // as the service's control handler returns, and the image is still mapped
    // for a moment after that. An installer that trusts the state alone can
    // replace a file that is still open.
    let pid = query_status(service).map_or(0, |s| s.dwProcessId);
    let mut status: SERVICE_STATUS = unsafe { std::mem::zeroed() };
    // SAFETY: the handle is valid, and the status outlives the call.
    let ok = unsafe { ControlService(service, SERVICE_CONTROL_STOP, &mut status) };
    let err = unsafe { GetLastError() };
    if ok == 0 && err != NOT_ACTIVE {
      unsafe {
        CloseServiceHandle(service);
      }
      let e = format!("cannot stop the core service (error {err})");
      crate::diag::line(&format!("service: {e}"));
      return Err(e);
    }
    // Fifteen seconds covers a core caught in the middle of an HTTP request.
    let deadline = Instant::now() + STOP_WAIT;
    let stopped = wait_until_at(deadline, || query_state(service) == Some(SERVICE_STOPPED));
    unsafe {
      CloseServiceHandle(service);
    }
    if !stopped {
      let e = format!(
        "the core service did not stop within {} s",
        STOP_WAIT.as_secs()
      );
      crate::diag::line(&format!("service: {e}"));
      return Err(e);
    }
    // STOPPED is the SCM's bookkeeping; the process is what holds the file.
    if pid != 0 && !wait_process_exit(pid, deadline.saturating_duration_since(Instant::now())) {
      let e = format!("the core process {pid} is still running after the stop");
      crate::diag::line(&format!("service: {e}"));
      return Err(e);
    }
    Ok(())
  }

  /// Poll `check` until it is true or `wait` elapses.
  fn wait_until(wait: Duration, mut check: impl FnMut() -> bool) -> bool {
    wait_until_at(Instant::now() + wait, &mut check)
  }

  /// [`wait_until`] with a deadline that a second wait can share.
  fn wait_until_at(deadline: Instant, mut check: impl FnMut() -> bool) -> bool {
    loop {
      if check() {
        return true;
      }
      if Instant::now() >= deadline {
        return false;
      }
      std::thread::sleep(POLL);
    }
  }

  /// Wait until the process object is gone.
  ///
  /// `OpenProcess` failing is the answer here: it means no process with that
  /// id exists any more (or it can never be opened, which for the core's own
  /// pid would be a different problem).
  fn wait_process_exit(pid: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
      // SAFETY: plain call; a successful handle is closed right away.
      let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
      if handle.is_null() {
        return true;
      }
      let left = deadline
        .saturating_duration_since(Instant::now())
        .as_millis()
        .min(u32::MAX as u128) as u32;
      // SAFETY: the handle came from OpenProcess and is closed below.
      let rc = unsafe { WaitForSingleObject(handle, left) };
      unsafe {
        CloseHandle(handle);
      };
      if rc == WAIT_OBJECT_0 {
        return true;
      }
      if Instant::now() >= deadline {
        return false;
      }
    }
  }

  fn status_text() -> Result<String, String> {
    let Some(service) = service_open(SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG) else {
      return Ok(format!("{CORE_SERVICE}: not installed"));
    };
    let state = query_state(service).unwrap_or(0);
    let start = query_start_type(service).unwrap_or(0);
    unsafe {
      CloseServiceHandle(service);
    }
    let state = match state {
      SERVICE_RUNNING => "running",
      SERVICE_STOPPED => "stopped",
      SERVICE_START_PENDING => "starting",
      SERVICE_STOP_PENDING => "stopping",
      _ => "unknown",
    };
    let start = match start {
      SERVICE_AUTO_START => "auto",
      SERVICE_DEMAND_START => "demand",
      _ => "disabled",
    };
    Ok(format!(
      "name               : {CORE_SERVICE}\
       \nstate              : {state}\
       \nstart_type         : {start}"
    ))
  }

  fn query_state(service: SC_HANDLE) -> Option<u32> {
    query_status(service).map(|status| status.dwCurrentState)
  }

  fn query_status(service: SC_HANDLE) -> Option<SERVICE_STATUS_PROCESS> {
    let mut status: SERVICE_STATUS_PROCESS = unsafe { std::mem::zeroed() };
    let mut needed = 0u32;
    // SAFETY: the buffer is exactly as large as the size passed, and lives
    // until the call returns.
    let ok = unsafe {
      QueryServiceStatusEx(
        service,
        SC_STATUS_PROCESS_INFO,
        &mut status as *mut _ as *mut u8,
        std::mem::size_of::<SERVICE_STATUS_PROCESS>() as u32,
        &mut needed,
      )
    };
    ok.ne(&0).then_some(status)
  }

  fn query_start_type(service: SC_HANDLE) -> Option<u32> {
    let mut needed = 0u32;
    // The first call only reports how much room the answer needs.
    // SAFETY: a null buffer with size 0 is the documented size query.
    unsafe {
      QueryServiceConfigW(service, std::ptr::null_mut(), 0, &mut needed);
    }
    if needed == 0 {
      return None;
    }
    let mut buffer = vec![0u32; (needed as usize).div_ceil(4)];
    // SAFETY: the buffer is aligned and at least `needed` bytes long.
    let ok = unsafe {
      QueryServiceConfigW(
        service,
        buffer.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
        needed,
        &mut needed,
      )
    };
    if ok == 0 {
      return None;
    }
    // SAFETY: a successful call filled the buffer with a QUERY_SERVICE_CONFIGW.
    let config = unsafe { &*(buffer.as_ptr() as *const QUERY_SERVICE_CONFIGW) };
    Some(config.dwStartType)
  }

  /// The image path the SCM stores for the core. It spells out the state
  /// directory, because the token the service runs under has no profile of its
  /// own.
  fn binary_path(a: &Autostart) -> String {
    format!(
      "\"{}\" core --service --state-dir \"{}\"",
      a.exe.display(),
      crate::config::machine_dir().display()
    )
  }

  /// Point an existing registration at the executable that is installed now.
  ///
  /// A major upgrade — and a reinstall of the package, which
  /// `AllowSameVersionUpgrades` turns into one — deliberately keeps the
  /// service so that autostart survives, and that also keeps the image path
  /// the previous package wrote. When the new package puts the executable
  /// somewhere else, the SCM would keep launching the old one (or fail), so
  /// the installer's `service-restore` hook rewrites the path first. No-op when
  /// the path already matches or nothing is registered.
  fn sync_image_path(a: &Autostart) -> Result<(), String> {
    let Some(service) = service_open(SERVICE_QUERY_CONFIG | SERVICE_CHANGE_CONFIG) else {
      return Ok(());
    };
    let current = query_binary_path(service);
    let wanted = binary_path(a);
    if current.as_deref() != Some(wanted.as_str()) {
      crate::diag::line(&format!("service: image path {current:?} -> {wanted}"));
    }
    // Applied even when the path already matches: the display name travels with
    // this call, and a renamed product has to reach upgraded machines too.
    let result = set_binary_path(service, &wanted);
    unsafe {
      CloseServiceHandle(service);
    }
    result.map_err(|e| format!("{e} (pointing the core service at {})", a.exe.display()))
  }

  fn query_binary_path(service: SC_HANDLE) -> Option<String> {
    let mut needed = 0u32;
    // The first call only reports how much room the answer needs.
    // SAFETY: a null buffer with size 0 is the documented size query.
    unsafe {
      QueryServiceConfigW(service, std::ptr::null_mut(), 0, &mut needed);
    }
    if needed == 0 {
      return None;
    }
    let mut buffer = vec![0u32; (needed as usize).div_ceil(4)];
    // SAFETY: the buffer is aligned and at least `needed` bytes long.
    let ok = unsafe {
      QueryServiceConfigW(
        service,
        buffer.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW,
        needed,
        &mut needed,
      )
    };
    if ok == 0 {
      return None;
    }
    // SAFETY: a successful call filled the buffer, and `lpBinaryPathName`
    // points inside it at a NUL-terminated string.
    let config = unsafe { &*(buffer.as_ptr() as *const QUERY_SERVICE_CONFIGW) };
    let start = config.lpBinaryPathName;
    if start.is_null() {
      return None;
    }
    unsafe {
      let mut len = 0usize;
      while *start.add(len) != 0 {
        len += 1;
      }
      Some(String::from_utf16_lossy(std::slice::from_raw_parts(
        start, len,
      )))
    }
  }

  fn open_manager(access: u32) -> Option<SC_HANDLE> {
    // SAFETY: plain Win32 call; the handle is closed by the caller.
    let handle = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), access) };
    (!handle.is_null()).then_some(handle)
  }

  fn service_open(access: u32) -> Option<SC_HANDLE> {
    let manager = open_manager(SC_MANAGER_CONNECT)?;
    let name = wide(CORE_SERVICE);
    // SAFETY: the manager handle is valid and the name outlives the call.
    let service = unsafe { OpenServiceW(manager, name.as_ptr(), access) };
    unsafe {
      CloseServiceHandle(manager);
    }
    (!service.is_null()).then_some(service)
  }

  fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
  }

  fn delete_task(name: &str) -> Result<(), String> {
    if !task_exists(name) {
      return Ok(());
    }
    expect_success(&["/Delete", "/TN", name, "/F"])
  }

  /// Delete every `thunet-tray-<user>` logon task on this machine.
  ///
  /// The uninstall runs as SYSTEM from the MSI, where no environment variable
  /// names the user whose task has to go (see the comment on
  /// `ServiceAction::Uninstall`), so the tasks are enumerated instead. An
  /// administrator - and SYSTEM - may delete another account's task.
  ///
  /// `Err` only when `schtasks` cannot be started at all: one task that refuses
  /// to go is logged and skipped, because an uninstall that half-finished must
  /// not be aborted by a stale registration.
  fn delete_all_tray_tasks() -> Result<(), String> {
    const PREFIX: &str = "thunet-tray-";
    let out = run(&["/Query", "/FO", "CSV", "/NH"])?;
    for name in crate::autostart::tray_task_names_from_csv(&decode(&out.stdout), PREFIX) {
      if let Err(e) = expect_success(&["/Delete", "/TN", &name, "/F"]) {
        crate::diag::line(&format!("service: cannot delete the task {name}: {e}"));
      }
    }
    Ok(())
  }

  /// `schtasks /XML` and `sc` print UTF-16 with a BOM on some consoles and
  /// plain (OEM/UTF-8) on others; accept either.
  fn decode(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
      let units: Vec<u16> = bytes[2..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
      String::from_utf16_lossy(&units)
    } else {
      String::from_utf8_lossy(bytes).into_owned()
    }
  }

  fn register(exe: &Path, args: &[String], name: &str) -> Result<(), String> {
    let user = current_user()?;
    let xml = task_xml(exe, args, &user);
    let path = std::env::temp_dir().join(format!("thunet-autostart-{}.xml", std::process::id()));
    write_utf16(&path, &xml)?;
    let result = expect_success(&[
      "/Create",
      "/TN",
      name,
      "/XML",
      &path.to_string_lossy(),
      "/F",
    ]);
    let _ = std::fs::remove_file(&path);
    result
  }

  fn task_exists(name: &str) -> bool {
    run(&["/Query", "/TN", name])
      .map(|out| out.status.success())
      .unwrap_or(false)
  }

  /// `Err` only when `schtasks.exe` cannot be started at all; a non-zero exit
  /// status is returned as `Ok` so callers can interpret it.
  fn run(args: &[&str]) -> Result<std::process::Output, String> {
    std::process::Command::new(system32("schtasks.exe"))
      .args(args)
      .creation_flags(CREATE_NO_WINDOW)
      .output()
      .map_err(|e| format!("schtasks: {e}"))
  }

  fn expect_success(args: &[&str]) -> Result<(), String> {
    let out = run(args)?;
    if out.status.success() {
      return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if err.is_empty() {
      format!("schtasks exited with {:?}", out.status.code())
    } else {
      err
    })
  }

  /// Full path so a hijacked `PATH` cannot redirect the call.
  fn system32(exe: &str) -> std::ffi::OsString {
    std::env::var_os("SystemRoot")
      .map(|root| Path::new(&root).join("System32").join(exe).into_os_string())
      .unwrap_or_else(|| exe.into())
  }

  /// The task runs as its owner, so the account must be spelled out; the
  /// domain is the machine name for local accounts and the tenant for AAD ones.
  fn current_user() -> Result<String, String> {
    let name = std::env::var("USERNAME").map_err(|_| "USERNAME is not set".to_string())?;
    Ok(match std::env::var("USERDOMAIN") {
      Ok(domain) if !domain.is_empty() => format!("{domain}\\{name}"),
      _ => name,
    })
  }

  /// `schtasks /Create /XML` wants a Unicode file with a BOM.
  fn write_utf16(path: &Path, text: &str) -> Result<(), String> {
    let mut bytes = Vec::with_capacity(text.len() * 2 + 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for unit in text.encode_utf16() {
      bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
  }

  /// A logon task with no delay: same trigger the other login-time clients
  /// use, so the app is scheduled alongside them rather than after the shell.
  fn task_xml(exe: &Path, args: &[String], user: &str) -> String {
    let args = args.join(" ");
    let args = if args.is_empty() {
      String::new()
    } else {
      format!("      <Arguments>{}</Arguments>\n", esc(&args))
    };
    format!(
      concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\n",
        "<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\n",
        "  <RegistrationInfo>\n",
        "    <Description>THUnet autostart</Description>\n",
        "  </RegistrationInfo>\n",
        "  <Triggers>\n",
        "    <LogonTrigger>\n",
        "      <Enabled>true</Enabled>\n",
        "      <UserId>{user}</UserId>\n",
        "    </LogonTrigger>\n",
        "  </Triggers>\n",
        "  <Principals>\n",
        "    <Principal id=\"Author\">\n",
        "      <UserId>{user}</UserId>\n",
        "      <LogonType>InteractiveToken</LogonType>\n",
        "      <RunLevel>LeastPrivilege</RunLevel>\n",
        "    </Principal>\n",
        "  </Principals>\n",
        "  <Settings>\n",
        "    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\n",
        "    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\n",
        "    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\n",
        "    <AllowHardTerminate>true</AllowHardTerminate>\n",
        "    <StartWhenAvailable>false</StartWhenAvailable>\n",
        "    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\n",
        "    <IdleSettings>\n",
        "      <StopOnIdleEnd>false</StopOnIdleEnd>\n",
        "      <RestartOnIdle>false</RestartOnIdle>\n",
        "    </IdleSettings>\n",
        "    <AllowStartOnDemand>true</AllowStartOnDemand>\n",
        "    <Enabled>true</Enabled>\n",
        "    <Hidden>false</Hidden>\n",
        "    <RunOnlyIfIdle>false</RunOnlyIfIdle>\n",
        "    <WakeToRun>false</WakeToRun>\n",
        "    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\n",
        "    <Priority>7</Priority>\n",
        "  </Settings>\n",
        "  <Actions Context=\"Author\">\n",
        "    <Exec>\n",
        "      <Command>{exe}</Command>\n",
        "{args}",
        "    </Exec>\n",
        "  </Actions>\n",
        "</Task>\n"
      ),
      user = esc(user),
      exe = esc(&exe.to_string_lossy()),
      args = args,
    )
  }

  fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
      .replace('<', "&lt;")
      .replace('>', "&gt;")
  }

  #[cfg(test)]
  mod tests {
    use super::{esc, task_xml};
    use std::path::Path;

    #[test]
    fn xml_carries_the_command_line() {
      let xml = task_xml(
        Path::new(r"C:\Tools\thunet.exe"),
        &["--minimized".to_string()],
        "PC\\me",
      );
      assert!(xml.contains("<Command>C:\\Tools\\thunet.exe</Command>"));
      assert!(xml.contains("<Arguments>--minimized</Arguments>"));
      assert!(xml.contains("<UserId>PC\\me</UserId>"));
    }

    #[test]
    fn xml_omits_empty_arguments() {
      let xml = task_xml(Path::new(r"C:\Tools\thunet.exe"), &[], "PC\\me");
      assert!(!xml.contains("<Arguments>"));
    }

    /// A state directory under a path with spaces survives the join, because
    /// the argument is quoted before the task XML is built.
    #[test]
    fn xml_keeps_a_quoted_state_directory_together() {
      let xml = task_xml(
        Path::new(r"C:\Tools\thunet.exe"),
        &[
          "--state-dir".to_string(),
          "\"C:\\Users\\alice\\My Apps\\state\"".to_string(),
        ],
        "PC\\me",
      );
      assert!(
        xml.contains(r#"<Arguments>--state-dir "C:\Users\alice\My Apps\state"</Arguments>"#),
        "{xml}"
      );
    }

    #[test]
    fn xml_escapes_markup() {
      assert_eq!(esc("a&b<c>d"), "a&amp;b&lt;c&gt;d");
      let xml = task_xml(Path::new(r"C:\a&b\thunet.exe"), &[], "PC\\me");
      assert!(xml.contains(r"<Command>C:\a&amp;b\thunet.exe</Command>"));
    }
  }
}

/// Android has no service manager and no tray: the background keep-alive
/// toggle (a foreground service) is the only thing that keeps the process
/// alive, and it is controlled from the window, not from here.
#[cfg(target_os = "android")]
mod imp {
  use super::{Autostart, ServiceAction};

  fn unsupported() -> String {
    "Android has no system service; use the background keep-alive setting".into()
  }

  pub fn tray_registered(_a: &Autostart) -> bool {
    false
  }

  pub fn core_registered() -> bool {
    false
  }

  pub fn core_starts_at_boot() -> bool {
    false
  }

  pub fn enable_tray(_a: &Autostart) -> Result<(), String> {
    Err(unsupported())
  }

  pub fn disable_tray(_a: &Autostart) -> Result<(), String> {
    Ok(())
  }

  pub fn refresh_tray(_a: &Autostart) -> Result<(), String> {
    Ok(())
  }

  pub fn enable_core(_a: &Autostart) -> Result<(), String> {
    Err(unsupported())
  }

  pub fn disable_core() -> Result<(), String> {
    Ok(())
  }

  pub fn prepare_service(_a: &Autostart) -> Result<bool, String> {
    Ok(false)
  }

  pub fn resume_after_update() -> Result<(), String> {
    Ok(())
  }

  pub fn purge_machine_state() -> Result<(), String> {
    Ok(())
  }

  pub fn service(_action: ServiceAction, _a: &Autostart) -> Result<String, String> {
    Err(unsupported())
  }

  pub fn service_direct(_action: ServiceAction, _a: &Autostart) -> Result<String, String> {
    Err(unsupported())
  }

  pub fn stop_for_update() -> Result<(), String> {
    Ok(())
  }
}

#[cfg(all(not(windows), not(target_os = "android")))]
mod imp {
  use std::path::PathBuf;

  use auto_launch::{AutoLaunch, AutoLaunchBuilder};

  use super::{Autostart, LoginStatus, ServiceAction, take_running_marker, write_running_marker};

  /// Name of the XDG desktop entry (`auto-launch` writes `<name>.desktop`).
  const APP_NAME: &str = "thunet";

  /// The entry's name. A portable window writes its own, so enabling it can
  /// never overwrite the installed window's file.
  fn app_name(a: &Autostart) -> String {
    if a.is_portable() {
      format!("{APP_NAME}-portable-{}", crate::config::state_tag())
    } else {
      APP_NAME.to_string()
    }
  }

  /// The background core as a systemd **system** unit. It needs no display, so
  /// it can start with the machine, before anybody logs in, and it is shared by
  /// every account.
  ///
  /// Named `thunet.service` so `systemctl start|stop|status thunet` works
  /// without the suffix.
  const CORE_UNIT: &str = "thunet.service";

  fn launcher(a: &Autostart) -> Result<AutoLaunch, String> {
    let args = a.args();
    AutoLaunchBuilder::new()
      .set_app_name(&app_name(a))
      .set_app_path(&a.exe.to_string_lossy())
      .set_args(&args)
      .build()
      .map_err(|e| e.to_string())
  }

  pub fn tray_registered(a: &Autostart) -> bool {
    launcher(a)
      .and_then(|l| l.is_enabled().map_err(|e| e.to_string()))
      .unwrap_or(false)
  }

  pub fn login_status(a: &Autostart) -> LoginStatus {
    if a.is_portable() {
      return LoginStatus {
        enabled: tray_registered(a),
        entry: format!("{}.desktop", app_name(a)),
        hint: "turn it on with `Start this window at login` in the settings page: a portable \
               window has no service"
          .into(),
      };
    }
    LoginStatus {
      enabled: core_starts_at_boot(),
      entry: CORE_UNIT.to_string(),
      hint: "turn it on with `thunet service enable` (asks for administrator rights; \
             `sudo systemctl enable thunet.service` where no polkit dialog can appear)"
        .into(),
    }
  }

  pub fn core_registered() -> bool {
    unit_present()
  }

  /// Whether the system manager starts it at boot.
  pub fn core_starts_at_boot() -> bool {
    unit_enabled()
  }

  /// The tray keeps using the XDG autostart entry: every desktop honours it,
  /// including the ones that never pull `graphical-session.target` (i3, sway).
  pub fn enable_tray(a: &Autostart) -> Result<(), String> {
    launcher(a)?.enable().map_err(|e| e.to_string())
  }

  pub fn disable_tray(a: &Autostart) -> Result<(), String> {
    launcher(a)?.disable().map_err(|e| e.to_string())
  }

  /// Run `direct` here, or in one elevated copy of this executable.
  ///
  /// The settings page (`Autostart::set_mode`) calls the two functions below
  /// directly, while the CLI goes through [`Autostart::service`], which asks
  /// for elevation itself. Without this branch the settings page wrote
  /// `/etc/systemd/system` as the logged-on user, got `EACCES`, left the mode
  /// unchanged and never reached the tray half of `set_mode`. Windows has the
  /// same branch inside its `enable_core`/`disable_core`.
  ///
  /// Linux only: macOS has no unit to write, so a prompt there would ask for
  /// rights the call does not need.
  #[cfg(target_os = "linux")]
  fn elevated(action: &str, direct: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if crate::elevate::is_elevated() {
      direct()
    } else {
      // The helper is this same executable (`service-admin <action>`), so the
      // second call enters through `service_direct` and runs `direct` as root.
      elevate(action)
    }
  }

  #[cfg(not(target_os = "linux"))]
  fn elevated(_action: &str, direct: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    direct()
  }

  /// Write the unit (if needed) and put it in the boot path. Both steps need
  /// administrator rights; `Autostart::service` elevates before calling this,
  /// and [`elevated`] covers the settings page.
  pub fn enable_core(a: &Autostart) -> Result<(), String> {
    elevated("enable", || {
      if !unit_present() {
        install_unit(a)?;
      }
      enable_unit()
    })
  }

  /// Stop starting the core automatically. A running core keeps running: the
  /// switch is about autostart, not about killing the session.
  pub fn disable_core() -> Result<(), String> {
    // Nothing is installed, so there is nothing to turn off - and no reason to
    // ask for a password. (`stop_starting_at_boot` on Windows does the same.)
    if !unit_present() {
      return Ok(());
    }
    elevated("disable", disable_unit)
  }

  /// The tray entry is the only one `--minimized` affects.
  pub fn refresh_tray(a: &Autostart) -> Result<(), String> {
    if tray_registered(a) {
      enable_tray(a)
    } else {
      Ok(())
    }
  }

  /// Start the core again if it was running when `prerm` stopped it.
  ///
  /// `prerm` runs the machine-wide quit, which records that state and stops the
  /// unit; `postinst` runs this as part of `service-restore`. `restart`, not `start`:
  /// a core that is still alive here - a stop that failed, or a package whose
  /// `prerm` left it running - is running the image that was just replaced. A
  /// core that was stopped - no marker and nothing active - is left alone, so
  /// an upgrade never resurrects a session the user turned off, whether or not
  /// autostart is enabled.
  #[cfg(target_os = "linux")]
  pub fn resume_after_update() -> Result<(), String> {
    let was_running = take_running_marker() || core_active();
    if !was_running || !unit_present() {
      return Ok(());
    }
    systemctl(&["restart", CORE_UNIT])
  }

  /// macOS has no service manager for the core, so nothing was stopped and
  /// nothing has to come back. The marker is still consumed, so a leftover from
  /// some earlier install cannot answer a later one.
  #[cfg(not(target_os = "linux"))]
  pub fn resume_after_update() -> Result<(), String> {
    let _ = take_running_marker();
    Ok(())
  }

  /// Remove the machine state directory. A `.deb` install does this from
  /// `postrm`, and a package manager owns that path there; this entry point is
  /// for an installation nobody uninstalls for you (a tarball), after
  /// `service uninstall` removed the unit. The caller's "still registered"
  /// guard keeps it away from a live service.
  ///
  /// `StateDirectory=thunet` under `DynamicUser=yes` keeps the real state in
  /// `/var/lib/private/thunet` (0700, owned by the transient service user) and
  /// leaves `/var/lib/thunet` as a symlink to it. The path this program knows
  /// is the link, and `remove_dir_all` refuses a symlink outright, so the
  /// sealed credential and the key used to survive an uninstall: remove the
  /// target first, then the link.
  #[cfg(target_os = "linux")]
  pub fn purge_machine_state() -> Result<(), String> {
    /// `remove_dir_all`, with "already gone" spelled as success.
    fn remove_tree(dir: &std::path::Path) -> Result<(), String> {
      match std::fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", dir.display())),
      }
    }

    let dir = crate::config::machine_dir();
    let meta = match std::fs::symlink_metadata(&dir) {
      Ok(meta) => meta,
      Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
      Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    if !meta.file_type().is_symlink() {
      return remove_tree(&dir);
    }
    let target = std::fs::read_link(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // A relative target is resolved against the link's own directory.
    let target = match dir.parent() {
      Some(parent) if target.is_relative() => parent.join(&target),
      _ => target,
    };
    remove_tree(&target)?;
    std::fs::remove_file(&dir).map_err(|e| format!("{}: {e}", dir.display()))
  }

  /// macOS has no machine-wide directory: `machine_dir()` is the user's own
  /// settings, which an uninstall must not delete.
  #[cfg(not(target_os = "linux"))]
  pub fn purge_machine_state() -> Result<(), String> {
    Ok(())
  }

  /// The package ships the unit. A portable install uses
  /// `thunet service install`, which needs administrator rights.
  pub fn prepare_service(_a: &Autostart) -> Result<bool, String> {
    Ok(false)
  }

  pub fn service(action: ServiceAction, a: &Autostart) -> Result<String, String> {
    if needs_admin(action) && !crate::elevate::is_elevated() {
      elevate(action_name(action))?;
      return Ok(already_done(action));
    }
    service_direct(action, a)
  }

  /// Stop the core for an install, recording whether the unit was running first.
  ///
  /// The marker is best effort - without it the resume leaves a stopped core
  /// alone - but a stop that fails must reach the installer, which turns it into
  /// an aborted install instead of leaving a half-replaced tree.
  pub fn stop_for_update() -> Result<(), String> {
    if let Err(e) = write_running_marker(core_active()) {
      crate::diag::line(&format!("service: cannot record the core state: {e}"));
    }
    if unit_present() {
      systemctl(&["stop", CORE_UNIT])?;
    }
    Ok(())
  }

  fn needs_admin(action: ServiceAction) -> bool {
    !matches!(action, ServiceAction::Status)
  }

  fn action_name(action: ServiceAction) -> &'static str {
    match action {
      ServiceAction::Install => "install",
      ServiceAction::Uninstall => "uninstall",
      ServiceAction::Enable => "enable",
      ServiceAction::Disable => "disable",
      ServiceAction::Start => "start",
      ServiceAction::Stop => "stop",
      ServiceAction::Restart => "restart",
      ServiceAction::Status => "status",
    }
  }

  fn already_done(action: ServiceAction) -> String {
    match action {
      ServiceAction::Install => format!("installed {CORE_UNIT} (not enabled)"),
      ServiceAction::Uninstall => format!("removed {CORE_UNIT}"),
      ServiceAction::Enable => "autostart enabled for the core".into(),
      ServiceAction::Disable => "autostart disabled for the core".into(),
      ServiceAction::Start => "core started".into(),
      ServiceAction::Stop => "core stopped".into(),
      ServiceAction::Restart => "core restarted".into(),
      ServiceAction::Status => "status".into(),
    }
  }

  /// The same two knobs as the Windows half above: `--machine` says which
  /// setup, `service-admin` says the elevation already happened.
  fn elevate(action: &str) -> Result<(), String> {
    crate::elevate::run_as_admin(&["--machine", "service-admin", action])
  }

  pub fn service_direct(action: ServiceAction, a: &Autostart) -> Result<String, String> {
    match action {
      ServiceAction::Install => {
        install_unit(a)?;
        Ok(format!("installed {CORE_UNIT} (not enabled)"))
      }
      ServiceAction::Uninstall => {
        remove_unit()?;
        Ok(format!("removed {CORE_UNIT}"))
      }
      ServiceAction::Enable => {
        enable_core(a)?;
        Ok("autostart enabled for the core".into())
      }
      ServiceAction::Disable => {
        disable_core()?;
        Ok("autostart disabled for the core".into())
      }
      ServiceAction::Start => {
        // Same first-use path as on Windows, where `Start` registers the
        // service when it does not exist yet: a portable install has no unit,
        // and plain `systemctl start` would only fail with "Unit thunet.service
        // not found". This runs inside the elevated helper (`service_direct`),
        // so writing `/etc/systemd/system` is allowed.
        if !unit_present() {
          install_unit(a)?;
        }
        systemctl(&["start", CORE_UNIT])?;
        Ok("core started".into())
      }
      ServiceAction::Stop => {
        systemctl(&["stop", CORE_UNIT])?;
        Ok("core stopped".into())
      }
      ServiceAction::Restart => {
        systemctl(&["restart", CORE_UNIT])?;
        Ok("core restarted".into())
      }
      ServiceAction::Status => Ok(systemctl_output(&["status", "--no-pager", CORE_UNIT])),
    }
  }

  #[cfg(target_os = "linux")]
  fn unit_path() -> Option<PathBuf> {
    Some(PathBuf::from("/etc/systemd/system").join(CORE_UNIT))
  }

  #[cfg(target_os = "linux")]
  fn package_unit_path() -> PathBuf {
    PathBuf::from("/usr/lib/systemd/system").join(CORE_UNIT)
  }

  #[cfg(target_os = "linux")]
  fn unit_text(a: &Autostart) -> String {
    format!(
      "[Unit]\n\
       Description=THUnet campus network client (background core)\n\
       # Start as soon as the base system is up: network-online.target waits\n\
       # for a network manager to report real connectivity, which can lag far\n\
       # behind boot, while the core retries on its own as the link comes up.\n\
       \n\
       [Service]\n\
       Type=simple\n\
       DynamicUser=yes\n\
       StateDirectory=thunet\n\
       StateDirectoryMode=0700\n\
       RuntimeDirectory=thunet\n\
       RuntimeDirectoryMode=0755\n\
       UMask=0077\n\
       ExecStart=\"{}\" core --machine\n\
       Restart=always\n\
       RestartSec=3\n\
       NoNewPrivileges=true\n\
       PrivateTmp=true\n\
       ProtectHome=true\n\
       ProtectSystem=strict\n\
       RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX AF_NETLINK\n\
       CapabilityBoundingSet=\n\
       LimitCORE=0\n\
       \n\
       [Install]\n\
       WantedBy=multi-user.target\n",
      a.exe.display()
    )
  }

  #[cfg(target_os = "linux")]
  fn unit_present() -> bool {
    unit_path().is_some_and(|p| p.exists()) || package_unit_path().exists()
  }

  #[cfg(target_os = "linux")]
  fn install_unit(a: &Autostart) -> Result<(), String> {
    let path = unit_path().ok_or("cannot locate /etc/systemd/system")?;
    if let Some(dir) = path.parent() {
      std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = unit_text(a);
    // Rewriting an unchanged unit would trigger a reload for nothing.
    if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
      std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
      let _ = systemctl(&["daemon-reload"]);
    }
    Ok(())
  }

  #[cfg(target_os = "linux")]
  fn unit_enabled() -> bool {
    systemctl(&["is-enabled", "--quiet", CORE_UNIT]).is_ok()
  }

  /// Whether the unit is running right now. This is what the installer records
  /// before it stops the core: the user's choice, not the autostart setting.
  #[cfg(target_os = "linux")]
  fn core_active() -> bool {
    systemctl(&["is-active", "--quiet", CORE_UNIT]).is_ok()
  }

  /// macOS has no unit at all, so nothing is ever running as a service.
  #[cfg(not(target_os = "linux"))]
  fn core_active() -> bool {
    false
  }

  #[cfg(target_os = "linux")]
  fn enable_unit() -> Result<(), String> {
    // Deliberately not `--now`: this switch is about what happens at the next
    // boot, exactly like the Windows service start type.
    systemctl(&["enable", CORE_UNIT])
  }

  #[cfg(target_os = "linux")]
  fn disable_unit() -> Result<(), String> {
    systemctl(&["disable", CORE_UNIT])
  }

  #[cfg(target_os = "linux")]
  fn remove_unit() -> Result<(), String> {
    let _ = systemctl(&["disable", "--now", CORE_UNIT]);
    if let Some(path) = unit_path() {
      let _ = std::fs::remove_file(path);
    }
    let _ = systemctl(&["daemon-reload"]);
    Ok(())
  }

  #[cfg(target_os = "linux")]
  fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("systemctl")
      .args(args)
      .output()
      .map_err(|e| format!("systemctl: {e}"))?;
    if out.status.success() {
      Ok(())
    } else {
      Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
  }

  /// Whatever `systemctl` printed, for `thunet service status`. An inactive
  /// unit exits non-zero, which is information rather than an error here.
  #[cfg(target_os = "linux")]
  fn systemctl_output(args: &[&str]) -> String {
    match std::process::Command::new("systemctl").args(args).output() {
      Ok(out) => {
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        text.trim_end().to_string()
      }
      Err(e) => format!("systemctl: {e}"),
    }
  }

  #[cfg(not(target_os = "linux"))]
  fn unit_present() -> bool {
    false
  }

  #[cfg(not(target_os = "linux"))]
  fn systemctl(_args: &[&str]) -> Result<(), String> {
    Err("this platform has no system service manager".into())
  }

  #[cfg(not(target_os = "linux"))]
  fn systemctl_output(_args: &[&str]) -> String {
    "this platform has no system service manager".into()
  }

  /// macOS: there is no service manager for the core (a LaunchAgent has no
  /// display-less equivalent), so it is started on demand — the status page's
  /// *Start* button or `thunet core` / `thunet service start`.
  #[cfg(not(target_os = "linux"))]
  fn install_unit(_a: &Autostart) -> Result<(), String> {
    Ok(())
  }

  #[cfg(not(target_os = "linux"))]
  fn unit_enabled() -> bool {
    // The LaunchAgent for the tray is what starts the core, so "core managed"
    // is not a separate thing here.
    false
  }

  #[cfg(not(target_os = "linux"))]
  fn enable_unit() -> Result<(), String> {
    Ok(())
  }

  #[cfg(not(target_os = "linux"))]
  fn disable_unit() -> Result<(), String> {
    Ok(())
  }

  #[cfg(not(target_os = "linux"))]
  fn remove_unit() -> Result<(), String> {
    Ok(())
  }
}
