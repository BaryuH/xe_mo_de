[CmdletBinding()]
param(
    [ValidateSet('Menu','Preview','Set','Cycle','Off','Restore','Eco','Quality')][string]$Action='Menu',
    [string]$Theme,
    [ValidateRange(1,86400)][int]$Seconds=45,
    [int]$Fps
)
$ErrorActionPreference='Stop'
$player = Join-Path $PSScriptRoot 'xemode.exe'
$settings = Join-Path $PSScriptRoot 'xemode-settings.exe'
$rate = @()
if ($PSBoundParameters.ContainsKey('Fps')) { $rate = @('--fps', $Fps) }

function Invoke-Scene($mode,$id) {
    if ($mode -in 'Set','Preview' -and !$id) {throw 'Supply -Theme with a number or ID from xemode --list.'}
    switch ($mode) {
        'Set'     { & $player --theme $id }
        'Preview' { & $player --preview $id @rate }
        'Cycle'   { & $player --cycle $Seconds @rate }
        'Eco'     { & $player --eco }
        'Quality' { & $player --quality }
        'Off'     { & $settings off }
        'Restore' { & $settings restore }
    }
    if ($LASTEXITCODE -ne 0) {throw "Xemode returned exit code $LASTEXITCODE."}
}
if ($Action -ne 'Menu') { Invoke-Scene $Action $Theme; return }

# The guide supplies English names and notes. Setup checks IDs against the player.
$gallery = @(foreach ($line in Get-Content (Join-Path $PSScriptRoot 'THEMES.md') -Encoding UTF8) {
    if ($line -match '^\| `([a-z_]+)` \| ([^|]+?) \| (.+?) \|$') {
        [pscustomobject]@{Id=$Matches[1]; Name=$Matches[2]; Notes=$Matches[3]}
    }
})
function Find-Scene($answer) {
    if ($answer -match '^\d{1,2}$' -and [int]$answer -gt 0 -and [int]$answer -le $gallery.Count) {return $gallery[[int]$answer-1]}
    foreach ($item in $gallery) {if ($item.Id -eq $answer) {return $item}}
}
Write-Host "`nXEMODE   /   Change background" -ForegroundColor Cyan
$width = if ([Console]::IsOutputRedirected) { 28 } else { [Console]::WindowWidth }
$cols = if ($width -gt 84) { 3 } elseif ($width -gt 56) { 2 } else { 1 }
$rows = [int][Math]::Ceiling($gallery.Count/$cols)
for ($i=0;$i -lt $rows;$i++) {
    for ($j=$i;$j -lt $gallery.Count;$j+=$rows) {
        Write-Host ('{0,2}  ' -f ($j+1)) -NoNewline -ForegroundColor Cyan
        Write-Host ('{0,-24}' -f $gallery[$j].Name) -NoNewline
    }
    Write-Host ''
}
$performance = if (Test-Path -LiteralPath (Join-Path $PSScriptRoot 'eco.enabled')) { 'Eco' } else { 'Quality' }
Write-Host "Number or ID to set a background.   E  Eco    H  Quality    [$performance]"
Write-Host 'O  Off     R  Restore     I  About a scene     Q  Cancel'
Write-Host 'P  Full-screen preview    C  Cycle previews    (Ctrl+C to exit)'
while ($true) {
    $answer = Read-Host 'Background'
    if (!$answer -or $answer -eq 'Q') {return}
    if ($answer -eq 'E') {Invoke-Scene Eco; return}
    if ($answer -eq 'H') {Invoke-Scene Quality; return}
    if ($answer -eq 'O') {Invoke-Scene Off; return}
    if ($answer -eq 'R') {Invoke-Scene Restore; return}
    if ($answer -eq 'C') {Invoke-Scene Cycle; return}
    $key = $answer
    if ($answer -in 'P','I') {
        $key = Read-Host 'Scene number or ID (Enter to go back)'
        if (!$key) {continue}
    }
    $item = Find-Scene $key
    if (!$item) {Write-Host 'Choose a theme from the list.' -ForegroundColor Yellow; continue}
    if ($answer -eq 'I') {
        Write-Host ("{0} / {1}" -f $item.Name,$item.Id) -ForegroundColor Cyan
        Write-Host $item.Notes
        continue
    }
    if ($answer -eq 'P') {Invoke-Scene Preview $item.Id} else {Invoke-Scene Set $item.Id}
    return
}
