# RPM %post: runs after the new package's files are in place.
#
# Fresh install ($1 == 1): the unit is unpacked but neither enabled nor
# started, exactly like the MSI, the .deb and the pacman package. Upgrade or
# reinstall ($1 >= 2): reload systemd so it sees the unpacked unit, then
# `service-restore` starts the core again only when %pre's quit found it
# running and reopens each window in the state it answered.
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload || true
fi
case "${1:-1}" in
  1) ;;
  *)
    /usr/bin/thunet --machine service-restore || true
    ;;
esac
