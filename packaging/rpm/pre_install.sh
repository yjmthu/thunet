# RPM %pre: runs before the new package's files are unpacked.
#
# RPM passes the number of package versions installed after the transaction as
# $1: 1 on a fresh install, 2 on an upgrade or reinstall. A fresh install has
# no unit registered or running yet, so there is nothing to stop. On an upgrade
# the old package is still installed; the machine-wide quit ends every
# machine-mode window, stops the core and records whether it was running so
# %post can put both back, mirroring the .deb's prerm and the pacman package's
# pre_upgrade.
case "${1:-1}" in
  1) ;;
  *)
    /usr/bin/thunet --machine quit --all-sessions --timeout 3000 || true
    ;;
esac
