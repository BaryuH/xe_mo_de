[CmdletBinding()]
param([string]$Compiler='ISCC.exe', [string]$ReleaseTag)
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
    if ($ReleaseTag -and $ReleaseTag -cne "v$version") {
        throw "Release tag $ReleaseTag must match Cargo.toml version v$version."
    }
    $licenseText | Set-Content -Encoding UTF8 -LiteralPath 'target\ThirdParty.txt'
    $ids=@(& '.\target\release\xemode.exe' --list | ForEach-Object {($_.TrimStart() -split '\s+',3)[1]})
    $gallery=@(Get-Content 'THEMES.md' | ForEach-Object {if ($_ -match '^\| `([a-z_]+)` \| ([^|]+?) \| (.+?) \|$') {$Matches[1]}})
    if (!$ids.Count -or ($ids -join ',') -cne ($gallery -join ',')) {throw 'Theme guide and compiled catalogue differ'}
    # Downsample the original two-times artwork once, not on a low-memory PC.
    Add-Type -AssemblyName System.Drawing
    $reef = [Drawing.Image]::FromFile((Resolve-Path 'scripts\reef.png').Path)
    try {
        $compact = [Drawing.Bitmap]::new(1008,1120)
        try {
            $g = [Drawing.Graphics]::FromImage($compact)
            try {
                $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.DrawImage($reef,0,0,1008,1120)
            } finally { $g.Dispose() }
            $compact.Save((Join-Path $PWD 'target\reef-eco.png'),[Drawing.Imaging.ImageFormat]::Png)
        } finally { $compact.Dispose() }
    } finally { $reef.Dispose() }
    & $Compiler /Qp "/DAppVersion=$version" 'installer\Xemode.iss'
    if ($LASTEXITCODE) {throw 'Inno Setup failed'}
    $file = "Xemode-Setup-$version-x64.exe"
    $hash = Get-FileHash -LiteralPath "dist\$file" -Algorithm SHA256
    # Match sha256sum --binary on Windows and Linux.
    [IO.File]::WriteAllText("$($hash.Path).sha256", "$($hash.Hash.ToLowerInvariant()) *$file`n")
    $hash
} finally {
    $env:RUSTFLAGS=$oldFlags
    Pop-Location
}
