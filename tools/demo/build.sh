#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
exec node ./build.mjs --engine-only "${1:-engine.bundle.js}"
