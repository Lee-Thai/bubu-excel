#!/usr/bin/env bash
# Downloads ironcalc_base from crates.io into vendor/ironcalc_base, then re-applies
# Bubu's patches from vendor/patches (see docs/decisions/0006-ironcalc-vendored.md).
#
# Usage: scripts/update-ironcalc.sh 0.9.1
# Then: set ironcalc = "<version>" in Cargo.toml, run cargo test --workspace
# and bubu-cli compare on the 2 sample files before committing.
set -euo pipefail

VERSION="${1:?Thiếu phiên bản, ví dụ: scripts/update-ironcalc.sh 0.9.1}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST="$ROOT/vendor/ironcalc_base"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

URL="https://static.crates.io/crates/ironcalc_base/ironcalc_base-$VERSION.crate"
echo "Tải $URL"
curl -fsSL "$URL" -o "$TMP/ironcalc_base.crate"
echo "sha256: $(shasum -a 256 "$TMP/ironcalc_base.crate" | cut -d' ' -f1)"
tar -xzf "$TMP/ironcalc_base.crate" -C "$TMP"

rm -rf "$DEST"
mv "$TMP/ironcalc_base-$VERSION" "$DEST"
shopt -s nullglob
for p in "$ROOT"/vendor/patches/*.patch; do
  echo "Áp $(basename "$p")"
  (cd "$DEST" && patch -p1 --forward --no-backup-if-mismatch < "$p")
done
echo "Xong. Chạy: cargo test --workspace && cargo run -p bubu-cli --release -- compare <file.xlsx>"
