$ErrorActionPreference = 'Continue'
$root = Split-Path $PSScriptRoot -Parent
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$flags = @(
    '-Ctarget-feature=+crt-static'
    "--remap-path-prefix=$root=yncorkit"
    "--remap-path-prefix=$cargoHome=cargo"
)
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
Push-Location $root
try {
    cargo build --release --locked -p yncorkit
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
    $folder = "target\dist\YncorKit-$version"
    New-Item -ItemType Directory -Force $folder -ErrorAction Stop | Out-Null
    Copy-Item target\release\YncorKit.exe, LICENSE, NOTICE, THIRD-PARTY-LICENSES.txt $folder -ErrorAction Stop
    Compress-Archive -Force "$folder\*" "$folder.zip"
} finally {
    Pop-Location
    Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
}
