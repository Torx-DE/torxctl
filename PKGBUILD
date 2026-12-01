# Maintainer: Epiczhul <76625941+Epiczhul@users.noreply.github.com>
# Set this to the GitHub organisation or user that hosts the Torx repositories.
_gh_org=Torx-DE
pkgname=torxctl-git
pkgver=0.1.0.r0.g0000000
pkgrel=1
pkgdesc='Command line control for the Torx Desktop Environment'
arch=(x86_64 aarch64)
url="https://github.com/${_gh_org}/torxctl"
license=(GPL3)
depends=(gcc-libs)
makedepends=(git cargo)
provides=(torxctl)
conflicts=(torxctl)
source=("torxctl::git+https://github.com/${_gh_org}/torxctl.git"
        "torx-libs::git+https://github.com/${_gh_org}/torx-libs.git")
sha256sums=(SKIP SKIP)

pkgver() {
    cd "$srcdir/torxctl"
    git describe --long --tags --abbrev=7 2>/dev/null | sed 's/^v//;s/\([^-]*-g\)/r\1/;s/-/./g' ||
        printf '0.1.0.r%s.g%s' "$(git rev-list --count HEAD)" "$(git rev-parse --short=7 HEAD)"
}

prepare() {
    cd "$srcdir/torxctl"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$srcdir/torxctl"
    export RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=target
    cargo build --release --offline
}

package() {
    cd "$srcdir/torxctl"
    install -Dm755 target/release/torxctl -t "$pkgdir/usr/bin/"
    install -Dm644 LICENSE                -t "$pkgdir/usr/share/licenses/$pkgname/"
}
