wasm-pack build --target web --release --out-dir pkg

if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
