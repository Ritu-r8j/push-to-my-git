pkgname=whisperflow-git
pkgver=0.1.0.r0.g0000000
pkgrel=1
pkgdesc="Local Whisper-based voice-to-text transcription tool"
arch=('x86_64')
url="https://github.com/yourusername/whisperflow"
license=('MIT')
depends=('gcc-libs' 'vulkan-headers')
makedepends=('cargo' 'git')
provides=('whisperflow')
conflicts=('whisperflow')
source=("git+https://github.com/yourusername/whisperflow.git")
sha256sums=('SKIP')

pkgver() {
    cd "${pkgname%-git}"
    git describe --long --tags --abbrev=7 | sed 's/^v//;s/\([^-]*-g\)/r\1/;s/-/./g'
}

build() {
    cd "${pkgname%-git}"
    cargo build --release
}

package() {
    cd "${pkgname%-git}"
    install -Dm755 target/release/whisperflow "$pkgdir/usr/bin/whisperflow"
    install -Dm644 README.md "$pkgdir/usr/share/doc/${pkgname}/README.md"
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/${pkgname}/LICENSE"
}
