//! The background tray host: the long-lived frontend process.
//!
//! On the desktop the app is two processes with one lifecycle: this host owns
//! the single-instance guard, the tray icon and the core link (and, where the
//! core is not a system service, the core thread itself), and starts a
//! short-lived window process on demand. Closing the window ends only that
//! process; the host stays in the tray, so nothing of eframe, the GPU driver
//! or the font stack is resident while the window is closed. Quit ends both.

use std::path::PathBuf;
use std::process::Child;
use std::time::{Duration, Instant, SystemTime};

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::config::Config;
use crate::i18n::{Lang, Texts};
use crate::ipc::Link;
use crate::proto::{Cmd, Ev, LinkEnv, PortalRows};
use crate::session::State;
use crate::single::Guard;
use crate::tray::{Action, Tray};

/// How often the loop wakes: tray clicks, doorbells, core events and the tray
/// icon all ride this tick. 50 ms is below any perceptible click latency and
/// costs nothing while the machine is idle.
const TICK: Duration = Duration::from_millis(50);

/// How long to wait before probing the local endpoint again.
const LINK_RETRY: Duration = Duration::from_secs(2);

/// How often the core is asked for its `CoreInfo` (build stamp, version).
const CORE_QUERY: Duration = Duration::from_secs(30);

/// How often `config.json` is checked for a language or privacy change made in
/// the window.
const CFG_CHECK: Duration = Duration::from_millis(500);

/// How long a window may take to close before it is ended outright.
const WINDOW_EXIT_TIMEOUT: Duration = Duration::from_secs(3);

/// Run the tray host until it quits. The guard the caller acquired is held until
/// then (or handed to a successor on a restart).
pub fn run(cfg: Config, minimized: bool, guard: Guard) -> Result<(), String> {
  let event_loop = EventLoop::new().map_err(|e| format!("event loop: {e}"))?;
  let host = Host::new(cfg, minimized, guard)?;
  let mut app = HostApp { host };
  event_loop
    .run_app(&mut app)
    .map_err(|e| format!("event loop: {e}"))
}

struct HostApp {
  host: Host,
}

impl ApplicationHandler for HostApp {
  fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

  fn window_event(
    &mut self,
    _event_loop: &ActiveEventLoop,
    _window_id: WindowId,
    _event: WindowEvent,
  ) {
  }

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
    crate::tray::pump_gtk();
    self.host.tick();
    if self.host.done {
      event_loop.exit();
    } else {
      event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + TICK));
    }
  }
}

type FileStamp = (u64, Option<SystemTime>);

fn file_stamp(path: &std::path::Path) -> Option<FileStamp> {
  let meta = std::fs::metadata(path).ok()?;
  Some((meta.len(), meta.modified().ok()))
}

fn config_stamp() -> Option<FileStamp> {
  file_stamp(&crate::config::path())
}

/// Build stamp of this process (see `build.rs`), seconds since the epoch.
fn own_build_epoch() -> u64 {
  env!("THUNET_BUILD_EPOCH").parse().unwrap_or(0)
}

/// Should this frontend replace itself with the file on disk?
///
/// All three conditions matter:
/// * the service must report a *newer* build: an equal one is a manual
///   stop/start or a plain restart and must leave the host alone, and a merely
///   different one could bounce against an older service forever;
/// * the stamp must be known (`0` is a core built before this field existed);
/// * the file this process would exec must have changed since it started,
///   otherwise a stale copy at a fixed path (a portable install next to a newer
///   system service) would restart itself forever.
fn should_restart(core_epoch: u64, own_epoch: u64, file_changed: bool) -> bool {
  file_changed && core_epoch > 0 && own_epoch > 0 && core_epoch > own_epoch
}

struct Host {
  lang: Lang,
  texts: &'static Texts,
  privacy: bool,
  cfg_stamp: Option<FileStamp>,
  next_cfg_check: Instant,
  tray: Tray,
  /// Whether the shell accepted a tray icon. Without one the host is only the
  /// owner of the window process: it starts with the window and ends when the
  /// window does.
  tray_ready: bool,
  /// Colour the shell accepted; a refusal stays pending and is retried.
  tray_rgb: Option<[u8; 3]>,
  tray_wrote_at: Option<Instant>,
  tray_warned: bool,
  link: Option<Link>,
  core_answered: bool,
  env: LinkEnv,
  state: State,
  info: PortalRows,
  next_link_try: Instant,
  next_core_query: Instant,
  /// The window process, while one is open.
  child: Option<Child>,
  exe_path: Option<PathBuf>,
  exe_stamp: Option<FileStamp>,
  /// Set once the host has ended its loop.
  done: bool,
  /// Held for the life of the process; `restart` hands it to the successor.
  guard: Option<Guard>,
}

impl Host {
  fn new(cfg: Config, minimized: bool, guard: Guard) -> Result<Self, String> {
    crate::tray::init_gtk()?;
    let portable = crate::ipc::portable();
    let autostart = crate::ui::autostart_entry(cfg.start_minimized, portable);
    if let Some(autostart) = &autostart {
      let _ = autostart.prepare_service();
      let _ = autostart.refresh_tray();
    }
    // A core that is not a system service (portable, or macOS) is a thread of
    // this process: it lives as long as the tray does, not as long as a window.
    if !crate::ipc::core_is_service() {
      if let Err(e) = crate::ipc::start_core(false) {
        crate::diag::line(&format!("host: cannot start the core: {e}"));
      }
    }
    let lang = Lang::from_setting(&cfg.lang);
    let texts = lang.texts();
    let tray = Tray::new(
      crate::ui::app_name(),
      texts,
      crate::icons::app_fill(State::Unknown),
    );
    let tray_ready = tray.available();
    let exe_path = crate::exe_path();
    let exe_stamp = exe_path.as_deref().and_then(file_stamp);
    let mut host = Self {
      lang,
      texts,
      privacy: cfg.privacy,
      cfg_stamp: config_stamp(),
      next_cfg_check: Instant::now() + CFG_CHECK,
      tray,
      tray_ready,
      tray_rgb: Some(crate::icons::app_fill(State::Unknown)),
      tray_wrote_at: Some(Instant::now()),
      tray_warned: false,
      link: None,
      core_answered: false,
      env: LinkEnv::empty(),
      state: State::Unknown,
      info: PortalRows::default(),
      next_link_try: Instant::now(),
      next_core_query: Instant::now(),
      child: None,
      exe_path,
      exe_stamp,
      done: false,
      guard: Some(guard),
    };
    if !minimized || !tray_ready {
      // Without a tray icon nothing could bring a hidden window back, so the
      // window starts visible whatever the setting says.
      host.show_window();
    }
    Ok(host)
  }

  fn send(&self, cmd: Cmd) {
    if let Some(link) = &self.link {
      link.send(cmd);
    }
  }

  fn tick(&mut self) {
    if self.done {
      return;
    }
    self.reap_child();
    if self.done {
      return;
    }
    while let Some(action) = self.tray.poll() {
      match action {
        Action::Connect => self.send(Cmd::Connect),
        Action::Disconnect => self.send(Cmd::Disconnect),
        Action::Show => self.show_window(),
        Action::Hide => self.close_window(),
        Action::Quit => self.quit(),
      }
      if self.done {
        return;
      }
    }
    if crate::single::show_requested() {
      self.show_window();
    }
    if !crate::ipc::portable() && crate::single::machine_quit_requested(self.child.is_none()) {
      self.quit();
      return;
    }
    if crate::single::quit_requested() {
      self.quit();
      return;
    }
    if crate::single::core_start_requested() {
      if let Err(e) = crate::ipc::start_core(false) {
        crate::diag::line(&format!("host: cannot start the core: {e}"));
      }
    }
    if Instant::now() >= self.next_cfg_check {
      self.next_cfg_check = Instant::now() + CFG_CHECK;
      self.reload_config();
    }
    self.ensure_link();
    self.drain_events();
    self.update_tray();
  }

  fn reap_child(&mut self) {
    let finished = self
      .child
      .as_mut()
      .is_some_and(|child| matches!(child.try_wait(), Ok(Some(_))));
    if finished {
      self.child = None;
      // With no tray icon the window process is the whole app, so its exit is
      // a quit (the same rule the window used when there was no tray).
      if !self.tray_ready {
        self.quit();
      }
    }
  }

  /// Show the window: raise the running window process, or start one.
  fn show_window(&mut self) {
    if let Some(child) = &mut self.child {
      match child.try_wait() {
        Ok(None) => {
          crate::single::request_window_show();
          return;
        }
        _ => self.child = None,
      }
    }
    let Some(exe) = self.exe_path.clone() else {
      crate::diag::line("host: cannot determine the executable path");
      return;
    };
    // Requests meant for the previous window process must not reach this one.
    crate::single::clear_window_requests();
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--window");
    #[cfg(windows)]
    {
      use std::os::windows::process::CommandExt as _;
      const CREATE_NO_WINDOW: u32 = 0x0800_0000;
      cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.spawn() {
      Ok(child) => {
        crate::diag::line("host: window started");
        self.child = Some(child);
      }
      Err(e) => crate::diag::line(&format!("host: cannot start the window: {e}")),
    }
  }

  /// Close the window process, giving it a moment to end through its own loop.
  fn close_window(&mut self) {
    let Some(mut child) = self.child.take() else {
      return;
    };
    crate::single::request_window_close();
    let deadline = Instant::now() + WINDOW_EXIT_TIMEOUT;
    loop {
      match child.try_wait() {
        Ok(Some(_)) | Err(_) => return,
        Ok(None) if Instant::now() >= deadline => {
          let _ = child.kill();
          let _ = child.wait();
          return;
        }
        Ok(None) => std::thread::sleep(Duration::from_millis(15)),
      }
    }
  }

  fn quit(&mut self) {
    if self.done {
      return;
    }
    self.close_window();
    self.done = true;
  }

  fn reload_config(&mut self) {
    let stamp = config_stamp();
    if stamp == self.cfg_stamp {
      return;
    }
    self.cfg_stamp = stamp;
    let cfg = Config::load();
    let lang = Lang::from_setting(&cfg.lang);
    if lang != self.lang {
      self.lang = lang;
      self.texts = lang.texts();
      self.tray.set_texts(self.texts);
    }
    self.privacy = cfg.privacy;
  }

  fn next_event(&self) -> Option<Ev> {
    self.link.as_ref()?.try_recv()
  }

  fn drain_events(&mut self) {
    while let Some(ev) = self.next_event() {
      match ev {
        Ev::State(state) => {
          self.core_answered = true;
          self.state = state;
        }
        Ev::Env(env) => {
          self.core_answered = true;
          self.env = env;
        }
        Ev::Info(rows) => {
          self.core_answered = true;
          self.info = rows;
        }
        Ev::Link(_) | Ev::Beat => {
          self.core_answered = true;
        }
        Ev::Core(info) => {
          self.core_answered = true;
          let file_changed = self.exe_path.as_deref().and_then(file_stamp) != self.exe_stamp;
          if should_restart(info.build_epoch, own_build_epoch(), file_changed) {
            self.restart();
          }
        }
        Ev::Log(_)
        | Ev::Error(_)
        | Ev::Notify { .. }
        | Ev::Credentials(_)
        | Ev::Status(_)
        | Ev::AcId(_) => {}
      }
    }
  }

  fn ensure_link(&mut self) {
    if self.link.as_ref().is_some_and(Link::alive) {
      if Instant::now() >= self.next_core_query {
        self.next_core_query = Instant::now() + CORE_QUERY;
        self.send(Cmd::CoreInfo);
      }
      return;
    }
    // Deliver what the dead link still holds, then forget its facts.
    self.drain_events();
    if self.link.take().is_some() {
      self.core_answered = false;
      self.state = State::Unknown;
      self.env = LinkEnv::empty();
      self.info = PortalRows::default();
    }
    if Instant::now() < self.next_link_try {
      return;
    }
    self.next_link_try = Instant::now() + LINK_RETRY;
    if let Ok(link) = crate::ipc::open_result() {
      self.link = Some(link);
      self.core_answered = false;
      // Ask who the core is on the next pass: its build stamp is what an
      // upgrade restart hangs on.
      self.next_core_query = Instant::now();
    }
  }

  /// Replace this host with a fresh launch of the executable on disk.
  ///
  /// Used when the core reports a newer build: this process still runs the
  /// replaced image. The window (if any) is closed first, the guard is
  /// released so the successor can take it, and the successor is started with
  /// the same window state.
  fn restart(&mut self) {
    let Some(exe) = self.exe_path.clone() else {
      return;
    };
    let visible = self.child.is_some();
    self.close_window();
    let mut cmd = std::process::Command::new(exe);
    cmd.arg(if visible { "--visible" } else { "--minimized" });
    #[cfg(windows)]
    {
      use std::os::windows::process::CommandExt as _;
      const CREATE_NO_WINDOW: u32 = 0x0800_0000;
      cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let old = self.guard.take();
    crate::single::release();
    match cmd.spawn() {
      Ok(_) => {
        // The successor owns the guard now: the old guard must not remove the
        // lock file it just created.
        if let Some(guard) = old {
          std::mem::forget(guard);
        }
        std::process::exit(0);
      }
      Err(e) => {
        crate::diag::line(&format!("host: cannot restart: {e}"));
        if let Some(guard) = crate::single::acquire() {
          if let Some(old) = old {
            std::mem::forget(old);
          }
          self.guard = Some(guard);
        } else {
          // Another instance owns the guard now; this one must not outlive it
          // or remove the new lock on the way out.
          if let Some(old) = old {
            std::mem::forget(old);
          }
          std::process::exit(0);
        }
      }
    }
  }

  fn update_tray(&mut self) {
    let words = crate::ui::tray_words(&self.env, self.state, self.core_answered, self.texts);
    let rgb = crate::icons::app_fill(words.palette);
    let now = Instant::now();
    if crate::tray::tray_write_due(self.tray_wrote_at, now) && self.tray_rgb != Some(rgb) {
      match self.tray.set_color(rgb) {
        Ok(()) => {
          self.tray_rgb = Some(rgb);
          self.tray_wrote_at = Some(now);
          self.tray_warned = false;
        }
        Err(e) => {
          if !self.tray_warned {
            self.tray_warned = true;
            crate::diag::line(&format!(
              "host: cannot recolour the tray icon ({e}); retrying"
            ));
          }
        }
      }
    }
    // The tooltip is set on every tick on purpose, and is not cached: an
    // unconditional write is what lets it recover from a shell hiccup without
    // state of its own.
    #[cfg(windows)]
    {
      let mut tip = format!("{} · {}", crate::ui::app_name(), words.label);
      if !words.detail.is_empty() {
        tip.push_str(" · ");
        tip.push_str(words.detail);
      }
      if self.state == State::LoggedIn {
        if let Some(ip4) = self.info.ip4 {
          tip.push_str(" · ");
          let ip4 = ip4.to_string();
          tip.push_str(crate::ui::private_value(&ip4, self.privacy));
        }
      }
      self.tray.set_tooltip(&tip);
    }
    // The tray menu speaks the same rules as the two buttons: a login where one
    // is the thing to do, a logout where a session of the portal's exists.
    self.tray.set_enabled(
      self.state != State::LoggedIn && self.env.login_possible(),
      self.env.logout_possible(self.state),
    );
  }
}

#[cfg(test)]
mod tests {
  use super::should_restart;

  #[test]
  fn only_a_newer_core_build_restarts_the_host() {
    // Same build (manual stop/start, plain restart): leave the host alone.
    assert!(!should_restart(100, 100, true));
    // A newer core whose file was replaced by an upgrade: restart once.
    assert!(should_restart(200, 100, true));
    // The file did not change, so a restart would run the same old binary.
    assert!(!should_restart(200, 100, false));
    // An older core, and one that predates the stamp.
    assert!(!should_restart(100, 200, true));
    assert!(!should_restart(0, 200, true));
    assert!(!should_restart(200, 0, true));
  }
}
