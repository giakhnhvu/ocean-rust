#!/usr/bin/env bash
set -euo pipefail

compose=(docker compose --env-file .env -f compose.dev.yaml)

"${compose[@]}" up --build -d --wait
"${compose[@]}" logs -f ocean-rust-dev
