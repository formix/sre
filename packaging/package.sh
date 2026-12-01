#!/bin/sh
# Builds the release files of one architecture into dist/:
#   sre-<release>-<arch>-linux.tar.gz   the static program, install.sh, docs
#   sre_<release>_<debarch>.deb         a Debian/Ubuntu package
#
#   packaging/package.sh x86_64      (or aarch64)
#
# Needs Rust with the <arch>-unknown-linux-musl target, a musl C compiler
# (musl-tools on Debian/Ubuntu) and dpkg-deb. SQLite is compiled in, so the
# program runs on any Linux of that architecture.
set -eu

arch=${1:-$(uname -m)}
case $arch in
    x86_64) debarch=amd64 ;;
    aarch64) debarch=arm64 ;;
    *) echo "package.sh: unsupported architecture $arch" >&2; exit 2 ;;
esac
target=$arch-unknown-linux-musl
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

cargo build --release --locked --target "$target" --features bundled-sqlite -p sre
bin=target/$target/release/sre
strip "$bin" 2>/dev/null || true
release=$("$bin" --version | sed -n 's/^sre \([^ ]*\).*/\1/p')
[ -n "$release" ] || { echo "package.sh: no release name from sre --version" >&2; exit 1; }

dist=$root/dist
mkdir -p "$dist"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The archive.
name=sre-$release-$arch-linux
mkdir "$work/$name"
cp "$bin" packaging/install.sh README.md LICENSE "$work/$name/"
tar -C "$work" --owner=0 --group=0 -czf "$dist/$name.tar.gz" "$name"

# The Debian package: /usr/bin/sre setgid games (not /usr/games, which
# sudo's secure_path leaves out, so that `sudo sre reset` works), /var/games/sre,
# the hourly maintenance (packaging/debian/).
deb=$work/deb
install -d "$deb/DEBIAN" "$deb/usr/bin" "$deb/etc/cron.d" "$deb/usr/share/doc/sre"
install -m 0755 "$bin" "$deb/usr/bin/sre"
install -m 0644 packaging/debian/cron "$deb/etc/cron.d/sre"
install -m 0644 README.md "$deb/usr/share/doc/sre/README.md"
install -m 0644 LICENSE "$deb/usr/share/doc/sre/copyright"
install -m 0755 packaging/debian/postinst packaging/debian/postrm "$deb/DEBIAN/"
echo /etc/cron.d/sre >"$deb/DEBIAN/conffiles"
size=$(du -sk "$deb/usr" "$deb/etc" | awk '{s += $1} END {print s}')
sed -e "s/@VERSION@/$release/" -e "s/@ARCH@/$debarch/" -e "s/@SIZE@/$size/" \
    packaging/debian/control >"$deb/DEBIAN/control"
dpkg-deb --root-owner-group --build "$deb" "$dist/sre_${release}_$debarch.deb" >/dev/null

(cd "$dist" && sha256sum "$name.tar.gz" "sre_${release}_$debarch.deb" >"SHA256SUMS-$arch")
ls -l "$dist"
