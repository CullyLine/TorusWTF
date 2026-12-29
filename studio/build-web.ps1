$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $bindgenVersion = '0.2.114'
    if ((& wasm-bindgen --version) -ne "wasm-bindgen $bindgenVersion") {
        throw "Install the matching CLI with cargo install wasm-bindgen-cli --version $bindgenVersion --locked"
    }

    $target = 'wasm32-unknown-unknown'
    $targetDirectory = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $wasm = Join-Path $targetDirectory "$target/web/torus_studio.wasm"
    & cargo build --locked --target $target --lib --profile web
    if ($LASTEXITCODE -ne 0) { throw 'Cargo failed to build the WebAssembly library.' }

    New-Item -ItemType Directory -Path dist -Force | Out-Null
    & wasm-bindgen --target web --out-dir dist --out-name torus --no-typescript $wasm
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed to package the web app.' }
    Copy-Item -LiteralPath 'index.html', 'assets/demo.mp3' -Destination dist -Force
    Get-ChildItem -LiteralPath public | Copy-Item -Destination dist -Recurse -Force
} finally {
    Pop-Location
}
