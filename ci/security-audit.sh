#!/usr/bin/env bash
set -euo pipefail

: "${RUNNER_TEMP:?Defina RUNNER_TEMP para uma pasta temporária}"
auditor="$PWD"
if [[ -n "${BASE_SHA:-}" ]] && git cat-file -e "$BASE_SHA:ci/security/__main__.py" 2>/dev/null; then
  auditor="$RUNNER_TEMP/auditor"
  rm -rf "$auditor"
  mkdir -p "$auditor"
  git archive "$BASE_SHA" ci | tar -x -C "$auditor"
fi
PYTHONPATH="$auditor" python3 -P -m ci.security audit
