#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
./build.sh /tmp/engine.bundle.js >/dev/null
python3 - "$1" <<'PY'
import sys
t=open('template.html').read(); e=open('/tmp/engine.bundle.js').read().replace('</script','<\\/script')
open(sys.argv[1],'w').write(t.replace('/*ENGINE*/',e))
PY
