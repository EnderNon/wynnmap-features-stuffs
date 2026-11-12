#!/bin/bash

if [[ "${TRUNK_PROFILE:-}" == "debug" ]]; then
  echo "not in release, skipping precompression"
  exit 0
fi

for ext in html css js wasm ttf; do
    find ./dist/.stage/ -type f -name "*.$ext" -exec brotli -kZvf {} +
done