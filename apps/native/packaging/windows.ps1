param(
    [string]$Iscc = 'ISCC.exe',
    [string]$Cargo = 'cargo',
    [string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
if (-not $OutputDirectory) {
    $OutputDirectory = Join-Path $repo 'dist/windows'
}
$output = (New-Item -ItemType Directory -Path $OutputDirectory -Force).FullName

$previousTarget = $env:CARGO_TARGET_DIR
$env:CARGO_TARGET_DIR = Join-Path $repo 'target'
try {
    $manifest = Join-Path $repo 'Cargo.toml'
    & $Cargo build --manifest-path $manifest --locked --release -p strata-native
    if ($LASTEXITCODE -ne 0) { throw "Cargo build falló ($LASTEXITCODE)." }

    $metadata = & $Cargo metadata --manifest-path $manifest --locked --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "Cargo metadata falló ($LASTEXITCODE)." }
    $notices = (New-Item -ItemType Directory -Path (Join-Path $env:CARGO_TARGET_DIR 'notices') -Force).FullName
    foreach ($package in ($metadata.packages | Where-Object source)) {
        $packageDir = Split-Path -Parent $package.manifest_path
        $licenses = Get-ChildItem -LiteralPath $packageDir -File |
            Where-Object Name -Match '^(LICENSE|LICENCE|COPYRIGHT|NOTICE|COPYING)([-_.]|$)'
        if ($licenses) {
            $destination = (New-Item -ItemType Directory -Path (Join-Path $notices "$($package.name)-$($package.version)") -Force).FullName
            foreach ($license in $licenses) {
                Copy-Item -LiteralPath $license.FullName -Destination $destination -Force
            }
        }
    }

    & $Iscc "/O$output" (Join-Path $PSScriptRoot 'strata.iss')
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup falló ($LASTEXITCODE)." }
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
}
