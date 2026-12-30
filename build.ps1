# Build or run wasabi from PowerShell.
#   .\build.ps1              cargo build
#   .\build.ps1 -Release     cargo build --release
#   .\build.ps1 -Run         cargo run
#   .\build.ps1 -Run -Release
#   .\build.ps1 -Plugins     also build the WASM plugins
[CmdletBinding()]
param(
    [switch]$Release,
    [switch]$Run,
    [switch]$Plugins
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "cargo was not found. Install Rust from https://rustup.rs and reopen PowerShell."
}

$hostLine = rustc -vV | Select-String "^host:"
if ($hostLine -notmatch "windows-msvc") {
    throw "wasabi on Windows needs the MSVC toolchain (x86_64-pc-windows-msvc). Current: $hostLine"
}

$cargoArgs = @()
if ($Release) {
    $cargoArgs += "--release"
}

if ($Plugins) {
    $pluginTarget = "wasm32-wasip2"
    rustup target add $pluginTarget | Out-Null
    Get-ChildItem -Path (Join-Path $PSScriptRoot "plugins") -Directory | ForEach-Object {
        Push-Location $_.FullName
        try {
            cargo build --locked --release --target $pluginTarget
            if ($LASTEXITCODE -ne 0) {
                throw "plugin build failed in $($_.Name)"
            }
        }
        finally {
            Pop-Location
        }
    }
}

if ($Run) {
    cargo run @cargoArgs
}
else {
    cargo build @cargoArgs
}

if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
