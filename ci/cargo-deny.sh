#!/usr/bin/env bash
set -euo pipefail

: "${RUNNER_TEMP:?Defina RUNNER_TEMP para uma pasta temporária}"
mkdir -p "$RUNNER_TEMP"
name=cargo-deny-0.22.3-x86_64-unknown-linux-musl
archive="$RUNNER_TEMP/$name.tar.gz"
curl --fail --location --retry 3 \
  --output "$archive" \
  "https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/$name.tar.gz"
printf '%s  %s\n' \
  f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c \
  "$archive" | sha256sum --check --strict
tar -xzf "$archive" -C "$RUNNER_TEMP" "$name/cargo-deny"
"$RUNNER_TEMP/$name/cargo-deny" --locked check advisories bans sources
