#!/usr/bin/env sh
# Install cmake using the system package manager.
set -eu

if command -v cmake >/dev/null 2>&1; then
    echo "cmake is already installed: $(cmake --version | head -n 1)"
    exit 0
fi

as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        echo "error: need root (run as root or install sudo)" >&2
        exit 1
    fi
}

if command -v apt-get >/dev/null 2>&1; then
    as_root apt-get update
    as_root apt-get install -y cmake
elif command -v dnf >/dev/null 2>&1; then
    as_root dnf install -y cmake
elif command -v yum >/dev/null 2>&1; then
    as_root yum install -y cmake
elif command -v pacman >/dev/null 2>&1; then
    as_root pacman -Sy --noconfirm cmake
elif command -v zypper >/dev/null 2>&1; then
    as_root zypper --non-interactive install cmake
elif command -v apk >/dev/null 2>&1; then
    as_root apk add --no-cache cmake
elif command -v xbps-install >/dev/null 2>&1; then
    as_root xbps-install -Sy cmake
elif command -v eopkg >/dev/null 2>&1; then
    as_root eopkg install -y cmake
elif command -v emerge >/dev/null 2>&1; then
    as_root emerge --ask=n dev-build/cmake
elif command -v brew >/dev/null 2>&1; then
    brew install cmake
elif command -v pkg >/dev/null 2>&1; then
    as_root pkg install -y cmake
else
    echo "error: unsupported package manager; install cmake manually" >&2
    exit 1
fi

echo "installed: $(cmake --version | head -n 1)"
