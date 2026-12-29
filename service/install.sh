#!/bin/sh
# Install rust-axum-askama as a service on FreeBSD (rc.d) or Linux (systemd, or
# SysV init on Debian-style systems). Run as root after "cargo build --release".
# Run it again to upgrade, then restart the service.
#
# Usage: service/install.sh [path-to-binary]

set -eu

here=$(cd "$(dirname "$0")" && pwd)
binary=${1:-$here/../target/release/rust-axum-askama}

die() {
    echo "$*" >&2
    exit 1
}

[ "$(id -u)" -eq 0 ] || die "Run this script as root"
[ -f "$binary" ] || die "$binary not found, run: cargo build --release"

case "$(uname -s)" in
FreeBSD) system=freebsd ;;
Linux)
    if [ -d /run/systemd/system ]; then
        system=systemd
    elif command -v update-rc.d >/dev/null && command -v start-stop-daemon >/dev/null; then
        system=sysv
    else
        die "Found neither systemd nor Debian-style SysV init"
    fi
    ;;
*) die "Unsupported system: $(uname -s)" ;;
esac

install -d -m 755 /usr/local/bin
install -m 755 "$binary" /usr/local/bin/rust-axum-askama

case $system in
freebsd)
    install -d -m 755 /usr/local/etc/rc.d /usr/local/etc/newsyslog.conf.d
    install -m 555 "$here/freebsd/rust_axum_askama" /usr/local/etc/rc.d/rust_axum_askama
    install -m 644 "$here/freebsd/newsyslog.conf" /usr/local/etc/newsyslog.conf.d/rust_axum_askama.conf
    start="sysrc rust_axum_askama_enable=YES && service rust_axum_askama start"
    restart="service rust_axum_askama restart"
    logs="tail -f /var/log/rust_axum_askama.log"
    ;;
systemd)
    install -m 644 "$here/systemd/rust-axum-askama.service" /etc/systemd/system/rust-axum-askama.service
    systemctl daemon-reload
    start="systemctl enable --now rust-axum-askama"
    restart="systemctl restart rust-axum-askama"
    logs="journalctl -u rust-axum-askama -o cat -f"
    ;;
sysv)
    install -m 755 "$here/sysv/rust-axum-askama" /etc/init.d/rust-axum-askama
    if [ -d /etc/logrotate.d ]; then
        install -m 644 "$here/sysv/logrotate" /etc/logrotate.d/rust-axum-askama
    fi
    start="update-rc.d rust-axum-askama defaults && service rust-axum-askama start"
    restart="service rust-axum-askama restart"
    logs="tail -f /var/log/rust-axum-askama.log"
    ;;
esac

echo "Installed for $system."
echo "  Enable at boot and start: $start"
echo "  Restart after an upgrade: $restart"
echo "  Follow the log:           $logs"
