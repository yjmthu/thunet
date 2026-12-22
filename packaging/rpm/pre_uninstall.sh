# RPM %preun: runs before the package's files are removed.
#
# A real removal passes $1 == 0: end the windows and stop the core while the
# binary is still on disk. During an upgrade the old package's %preun gets
# $1 == 1 and does nothing; the new package's %pre already did the quit.
if [ "${1:-0}" -eq 0 ]; then
  /usr/bin/thunet --machine quit --all-sessions --timeout 3000 || true
fi
