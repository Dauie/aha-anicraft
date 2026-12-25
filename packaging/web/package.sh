#!/usr/bin/env bash
# The web editor as a release download (#210, ADR 0036, docs/web.md):
#
#   $DIST/anicraft-web-<version>.zip
#
# a static site (index.html, the loader, the module, the icon and the user guide) to unzip onto
# any web server. This is the app's side of the family release workflow's web job
# (storytold/craft-common-actions, `has-web`), which runs this script and uploads
# dist/release/*; the Web CI job runs it too, so it never breaks unnoticed.
#
# Shared CI can provision the exact locked CLI in a temporary directory. Local builds never install it.
set -euo pipefail
# shellcheck source=../env.sh
. "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
cd "$ROOT"
command -v zip >/dev/null || { echo "error: zip not found (apt install zip)" >&2; exit 1; }

WANT="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/version = |"/, ""); print; exit }' Cargo.lock)"
if ! command -v wasm-bindgen >/dev/null || [[ "$(wasm-bindgen --version | awk '{ print $2 }')" != "$WANT" ]]; then
  if [[ "${GITHUB_ACTIONS:-}" != true || ! "$WANT" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "error: provision the wasm-bindgen CLI pinned by Cargo.lock before packaging" >&2
    exit 1
  fi
  tools="$(mktemp -d)"
  trap 'rm -rf -- "$tools"' EXIT
  cargo install --root "$tools" wasm-bindgen-cli --version "=$WANT" --locked
  export PATH="$tools/bin:$PATH"
fi

scripts/build-web.sh
for f in index.html entry.js editor.css anicraft.js anicraft_bg.wasm anicraft.png guide/index.html licenses/NOTICE licenses/LICENSE-MIT licenses/LICENSE-APACHE licenses/ATTRIBUTION.md; do
  [[ -s "web/$f" ]] || { echo "error: web/$f is missing or empty" >&2; exit 1; }
done

ZIP="$DIST/anicraft-web-$VERSION.zip"
rm -f "$ZIP"
(cd web && zip -q -r -X "$ZIP" .)
echo "$ZIP: $(( $(wc -c <"$ZIP" | tr -d ' ') / 1024 )) KB"
