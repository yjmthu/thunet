# RPM %postun: runs after the package's files have been removed.
#
# Only a real removal ($1 == 0) drops the machine state and the registration;
# during an upgrade the old package's %postun gets $1 == 1 and keeps both.
if [ "${1:-0}" -ne 0 ]; then
  exit 0
fi

# Remove the tray autostart entry each user's own copy left in their home. XDG
# has no shared place for it, so the package is the only thing that can delete
# it. Only the file this application writes is removed: `~/.config/thunet`
# (preferences) and everything else in the home stay, because they belong to
# the user, not to the package. Homes come from `getent passwd` rather than an
# assumed /home (ostree uses /var/home, root's is /root).
remove_tray_entries() {
  for home in $(getent passwd | awk -F: '$3 >= 1000 && $3 != 65534 && $7 !~ /(nologin|false)$/ {print $6}') /root; do
    file="$home/.config/autostart/thunet.desktop"
    [ -f "$file" ] || continue
    grep -q thunet "$file" 2>/dev/null || continue
    rm -f "$file" || true
  done
}

# `StateDirectory=thunet` under `DynamicUser=yes` keeps the real state in
# /var/lib/private/thunet (0700, owned by the transient service user) and
# leaves /var/lib/thunet as a symlink to it. `rm -rf` on the link removes the
# link only, so the sealed credential and the key would outlive the product;
# the private path needs naming explicitly.
rm -rf /var/lib/thunet /var/lib/private/thunet
# The quit step's two records - and the transient socket of the machine-wide
# signal - live in /run, not in the state directory: `RuntimeDirectory=thunet`
# is deleted by systemd when the unit stops. `%post` only deletes them by
# reading them; a real removal never runs it, so whatever is left over goes
# here. `/run` is tmpfs, so this is only about not leaving them behind until
# the next reboot.
rm -f /run/thunet-quit-record /run/thunet-core-was-running /run/thunet-quit.sock
remove_tray_entries
# Only a real removal drops the registration; an upgrade never reaches here.
# The boot symlink would dangle once the unit file is gone.
if [ -d /run/systemd/system ]; then
  systemctl disable thunet.service || true
  systemctl daemon-reload || true
fi
