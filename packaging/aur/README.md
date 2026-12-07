# AUR `ticketd-bin`

`PKGBUILD` repackages the release `.deb` for Arch; it does not build from source.
It also installs the empty marker `/usr/lib/ticketd/updates-managed-externally`,
which turns off the desktop's in-app updater. The `.deb` and `.rpm` never ship it.

The copy here is a template pinned to a published stable release. On each stable
release the release automation renders `pkgver`, `pkgrel=1` and `sha256sums` into
a clone of the AUR repository, regenerates `.SRCINFO` there with
`makepkg --printsrcinfo`, and pushes. It never commits back to this repository, so
keep `pkgver` and each checksum on its own plain, single-line assignment. The
`.deb` and `LICENSE` sums come from the release's `SHA256SUMS`, and the third is
the sum of `SHA256SUMS` itself.

When you edit `PKGBUILD`, regenerate `.SRCINFO` on Arch (`makepkg --printsrcinfo > .SRCINFO`)
and commit both. `pkgver` cannot contain `-`, so prereleases are not published.
Never publish a release whose desktop predates the marker check: it would run `dpkg` on Arch.
