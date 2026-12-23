[CmdletBinding()]
param([string]$Compiler='ISCC.exe')
$ErrorActionPreference='Stop'
$oldFlags=$env:RUSTFLAGS
Push-Location (Split-Path $PSScriptRoot)
try {
    $env:RUSTFLAGS="$oldFlags -C target-feature=+crt-static".Trim()
    cargo build --release --locked --bins
    if ($LASTEXITCODE) { throw 'Cargo build failed' }
    $metadata=cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'Could not read dependency licenses'}
    $licenseText=foreach ($p in $metadata.packages) {
        if ($p.id -eq $metadata.resolve.root) { $version=$p.version; continue }
        $dir=Split-Path $p.manifest_path
        $license=Get-ChildItem -LiteralPath $dir -File | Where-Object Name -match '^LICENSE(-MIT)?(\.md)?$' | Sort-Object Name -Descending | Select-Object -First 1
        if (!$license) {throw "Missing license for $($p.name)"}
        "$($p.name) $($p.version)  $($p.repository)"
        [IO.File]::ReadAllText($license.FullName)
    }
    $licenseText | Set-Content -Encoding UTF8 -LiteralPath 'target\ThirdParty.txt'
    $ids=@(& '.\target\release\ambient.exe' --list | ForEach-Object {($_ -split '\s+')[0]})
    $gallery=@(Get-Content 'THEMES.md' | ForEach-Object {if ($_ -match '^\| `([a-z_]+)` \| ([^|]+?) \| (.+?) \|$') {$Matches[1]}})
    if (!$ids.Count -or (Compare-Object $ids $gallery)) {throw 'Theme guide and compiled catalogue differ'}
    & $Compiler /Qp "/DAppVersion=$version" 'installer\Ambient.iss'
    if ($LASTEXITCODE) {throw 'Inno Setup failed'}
    Get-FileHash "dist\Ambient-Setup-$version-x64.exe" -Algorithm SHA256
} finally {
    $env:RUSTFLAGS=$oldFlags
    Pop-Location
}
