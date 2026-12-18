#!/bin/sh
# Every Rust tool the gate runs is the build .prototools pins, on every
# host: rust-toolchain.toml names the same version, and rustc, cargo,
# clippy and rustfmt each report it, as timber's check-toolchain.sh holds
# them; cargo-deny, which root:licenses runs, is the version devenv.nix
# asserts of nixpkgs' build; and the bun .prototools pins for the pool and
# timber's job is the one devenv.nix asserts, which the shell's bun
# reports. A tool found in another toolchain, a runner's rustup default
# say, fails here rather than holding the tree to another version's rules.
set -eu

fail() {
  echo "check-toolchain: $*" >&2
  exit 1
}

pin=$(sed -n 's/^rust *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$pin" ] || fail ".prototools pins no rust"
channel=$(sed -n 's/^channel *= *"\(.*\)"$/\1/p' rust-toolchain.toml)
[ "$channel" = "$pin" ] || fail "rust-toolchain.toml names ${channel:-no channel}, .prototools pins $pin"

rustc=$(rustc -vV)
[ "$(printf '%s\n' "$rustc" | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "rustc is not $pin: $(rustc --version)"
[ "$(cargo -vV | sed -n 's/^release: //p')" = "$pin" ] ||
  fail "cargo is not $pin: $(cargo --version)"

# clippy and rustfmt carry the commit of the rustc they ship with.
commit=$(printf '%s\n' "$rustc" | sed -n 's/^commit-hash: \(.\{9\}\).*/\1/p')
same() {
  case $2 in
  *"($commit"*) ;;
  *) fail "$1 is not $pin's: $2" ;;
  esac
}
same clippy "$(cargo clippy --version)"
same rustfmt "$(rustfmt --version)"
echo "rustc, cargo, clippy and rustfmt are $pin"

# cargo-deny, which root:licenses runs over the license of each crate that
# the workspace's build resolves (a-tools-dependencies-leave-its-license-free),
# the version devenv.nix asserts.
deny=$(sed -n 's/^ *assert pkgs\.cargo-deny\.version == "\(.*\)";$/\1/p' devenv.nix)
[ -n "$deny" ] || fail "devenv.nix asserts no cargo-deny version"
[ "$(cargo deny --version)" = "cargo-deny $deny" ] ||
  fail "cargo-deny is not $deny: $(cargo deny --version)"
echo "cargo-deny is $deny"

# bun, which runs the site's checks and wrote site/bun.lock, the version
# devenv.nix asserts of nixpkgs' build, which .prototools pins too: proto
# installs that pin on the pool that builds the site's archive and in
# timber.yml's job that deploys it, so the two pins name one release.
bun=$(sed -n 's/^ *assert pkgs\.bun\.version == "\(.*\)";$/\1/p' devenv.nix)
[ -n "$bun" ] || fail "devenv.nix asserts no bun version"
bun_pin=$(sed -n 's/^bun *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$bun_pin" ] || fail ".prototools pins no bun"
[ "$bun_pin" = "$bun" ] || fail ".prototools pins bun $bun_pin, devenv.nix asserts $bun"
[ "$(bun --version)" = "$bun" ] || fail "bun is not $bun: $(bun --version)"
echo "bun is $bun, as .prototools pins it"
