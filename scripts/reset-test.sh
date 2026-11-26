#!/usr/bin/env bash
# Wipes the sandbox database (./data-test). Never touches ./data.
# Stop the sandbox server first.
set -euo pipefail
cd "$(dirname "$0")/.."
rm -rf ./data-test
echo "Sandbox ./data-test wiped."
