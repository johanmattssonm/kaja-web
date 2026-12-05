#!/bin/bash
set -e
wasm-pack build --target web --release --out-dir pkg
