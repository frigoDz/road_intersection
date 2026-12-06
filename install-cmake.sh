#!/usr/bin/env sh
# Install cmake using the system package manager, with a no-root fallback
# that downloads a prebuilt CMake release.
set -eu

CMAKE_VERSION=3.31.6

local_prefix="$HOME/.local"
bin_dir="$local_prefix/bin"
# ~/.cargo/bin is on PATH for anyone who can run cargo; prefer it.
if [ -d "$HOME/.cargo/bin" ]; then
    bin_dir="$HOME/.cargo/bin"
fi

have_cmake() {
    command -v cmake >/dev/null 2>&1
}

as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        echo "warning: need root to use the package manager" >&2
        return 1
    fi
}

install_via_pkg() {
    if command -v apt-get >/dev/null 2>&1; then
        as_root apt-get update && as_root apt-get install -y cmake
    elif command -v dnf >/dev/null 2>&1; then
        as_root dnf install -y cmake
    elif command -v yum >/dev/null 2>&1; then
        as_root yum install -y cmake
    elif command -v pacman >/dev/null 2>&1; then
        as_root pacman -Syu --noconfirm cmake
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
        echo "warning: unsupported package manager" >&2
        return 1
    fi
}

install_prebuilt() {
    arch=$(uname -m)
    case "$arch" in
        x86_64 | amd64) asset="linux-x86_64" ;;
        aarch64 | arm64) asset="linux-aarch64" ;;
        *)
            echo "error: no prebuilt CMake for architecture '$arch'" >&2
            return 1
            ;;
    esac

    url="https://github.com/Kitware/CMake/releases/download/v${CMAKE_VERSION}/cmake-${CMAKE_VERSION}-${asset}.tar.gz"
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT

    echo "downloading $url"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$url" -o "$tmp/cmake.tar.gz"
    elif command -v wget >/dev/null 2>&1; then
        wget -O "$tmp/cmake.tar.gz" "$url"
    else
        echo "error: need curl or wget to download CMake" >&2
        return 1
    fi

    tar -xzf "$tmp/cmake.tar.gz" -C "$tmp"
    mkdir -p "$local_prefix"
    rm -rf "$local_prefix/cmake-$CMAKE_VERSION"
    mv "$tmp/cmake-$CMAKE_VERSION-$asset" "$local_prefix/cmake-$CMAKE_VERSION"
    mkdir -p "$bin_dir"
    ln -sf "$local_prefix/cmake-$CMAKE_VERSION/bin/cmake" "$bin_dir/cmake"
}

if have_cmake; then
    echo "cmake is already installed: $(cmake --version | head -n 1)"
    exit 0
fi

if install_via_pkg; then
    :
else
    echo "package manager install failed; falling back to prebuilt CMake" >&2
fi

# Make the fallback location visible for this check.
for d in "$bin_dir" "$local_prefix/bin"; do
    case ":$PATH:" in
        *":$d:"*) ;;
        *) PATH="$d:$PATH" ;;
    esac
done
export PATH

if ! have_cmake; then
    install_prebuilt || true
fi

if have_cmake; then
    echo "installed: $(cmake --version | head -n 1)"
else
    echo "error: cmake is still not installed" >&2
    echo "add $bin_dir to your PATH, then retry cargo run" >&2
    exit 1
fi
