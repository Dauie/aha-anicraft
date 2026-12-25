#!/usr/bin/env bash
# Rebuild the channel exports from approved Aha Flipbook PNGs. No downloads.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec python3 -IBS "$here/flipbook_icons.py" "$@"
