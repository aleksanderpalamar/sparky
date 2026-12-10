#!/usr/bin/env bash
set -euo pipefail

: "${RUNNER_TEMP:?Defina RUNNER_TEMP para uma pasta temporária}"
mkdir -p "$RUNNER_TEMP"
archive="$RUNNER_TEMP/gitleaks-8.30.1.tar.gz"
curl --fail --location --retry 3 \
  --output "$archive" \
  https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz
printf '%s  %s\n' \
  551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb \
  "$archive" | sha256sum --check --strict
tar -xzf "$archive" -C "$RUNNER_TEMP" gitleaks
"$RUNNER_TEMP/gitleaks" git --no-banner --redact --exit-code 1 .
