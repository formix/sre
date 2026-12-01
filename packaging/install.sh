#!/bin/sh
# Installs Solar Realms Elite (sre) from a release archive.
#
#   sudo ./install.sh            shared installation for every user of the machine
#   ./install.sh --user          for yourself only, in ~/.local/bin
#   sudo ./install.sh --uninstall   removes the program (keeps the galaxies)
#
# The shared installation follows docs/DESIGN.md, "Shared data": the program
# in /usr/local/bin, setgid group games; the galaxies in /var/games/sre,
# group games, mode 2775; an hourly maintenance in /etc/cron.d/sre.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
mode=shared
cron=yes
prefix=/usr/local
data=/var/games/sre

usage() {
    sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
    echo "Options: --user, --uninstall, --no-cron, --prefix DIR (default /usr/local)"
}

while [ $# -gt 0 ]; do
    case $1 in
        --user) mode=user ;;
        --uninstall) mode=uninstall ;;
        --no-cron) cron=no ;;
        --prefix) shift; prefix=${1:?--prefix needs a directory} ;;
        -h|--help) usage; exit 0 ;;
        *) echo "install.sh: unknown option $1" >&2; usage >&2; exit 2 ;;
    esac
    shift
done

need_root() {
    if [ "$(id -u)" -ne 0 ]; then
        echo "install.sh: $1 needs root: run it with sudo (or use --user)." >&2
        exit 1
    fi
}

case $mode in
user)
    install -d "$HOME/.local/bin"
    install -m 0755 "$here/sre" "$HOME/.local/bin/sre"
    echo "Installed $HOME/.local/bin/sre."
    case ":$PATH:" in
        *":$HOME/.local/bin:"*) ;;
        *) echo "Add ~/.local/bin to your PATH to run it as 'sre'." ;;
    esac
    cat <<MSG
Keep your galaxies in a directory of your own, for example:
    export SRE_DATA_DIR=~/sre-data
    sre reset      # create a galaxy
    sre            # play it
MSG
    ;;
shared)
    need_root "the shared installation"
    if ! getent group games >/dev/null; then
        groupadd --system games
        echo "Created the group games."
    fi
    install -d -o root -g games -m 2775 "$data"
    install -o root -g games -m 2755 "$here/sre" "$prefix/bin/sre"
    # install(1) may drop the setgid bit when it changes the group: set it last.
    chmod 2755 "$prefix/bin/sre"
    echo "Installed $prefix/bin/sre (setgid games) and $data."
    if [ "$cron" = yes ] && [ -d /etc/cron.d ]; then
        cat >/etc/cron.d/sre <<CRON
# Solar Realms Elite: the hourly and daily maintenance of every galaxy.
17 * * * * root $prefix/bin/sre maint >/dev/null
CRON
        chmod 0644 /etc/cron.d/sre
        echo "Installed the hourly maintenance in /etc/cron.d/sre."
    fi
    if [ -z "$(ls -A "$data/galaxies" 2>/dev/null)" ]; then
        cat <<MSG
No galaxy yet. Create one as root, then every user can play:
    sudo sre reset
    sre
MSG
    fi
    ;;
uninstall)
    need_root "--uninstall"
    rm -f "$prefix/bin/sre" /etc/cron.d/sre
    echo "Removed $prefix/bin/sre and /etc/cron.d/sre."
    echo "The galaxies are kept in $data; delete that directory to remove them."
    ;;
esac
