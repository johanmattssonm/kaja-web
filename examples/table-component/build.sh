#!/bin/sh
set -e

export CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow

wasm-pack build \
    --release \
    --target web \
    --out-dir pkg \
    --out-name main

cp index.html pkg/
cp loader.js pkg/
cp styles.css pkg/
