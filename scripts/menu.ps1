[CmdletBinding()]
param(
    [ValidateSet('Menu','Play','Set','Cycle','Off','Restore')][string]$Action='Menu',
    [string]$Theme,
    [ValidateRange(1,86400)][int]$Seconds=45,
    [int]$Fps=30
)
$ErrorActionPreference='Stop'
$player = Join-Path $PSScriptRoot 'ambient.exe'
$settings = Join-Path $PSScriptRoot 'ambient-settings.exe'
# The design guide doubles as the English gallery. The Rust catalogue validates IDs.
$gallery = @(foreach ($line in Get-Content (Join-Path $PSScriptRoot 'THEMES.md') -Encoding UTF8) {
    if ($line -match '^\| `([a-z_]+)` \| ([^|]+?) \| (.+?) \|$') {
        [pscustomobject]@{Id=$Matches[1]; Name=$Matches[2]; Notes=$Matches[3]}
    }
})
function Choose-Theme {
    Write-Host ''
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
    while ($true) {
        $answer = Read-Host 'Number or theme ID (Enter to go back)'
        if (!$answer) {return}
        if ($answer -match '^\d{1,2}$' -and [int]$answer -gt 0 -and [int]$answer -le $gallery.Count) {return $gallery[[int]$answer-1]}
        foreach ($item in $gallery) {if ($item.Id -eq $answer) {return $item}}
        Write-Host 'Choose a theme from the list.' -ForegroundColor Yellow
    }
}
function Invoke-Scene($mode,$id) {
    if ($mode -in 'Set','Play' -and $id -cnotin $gallery.Id) {throw 'Use a theme ID from ambient --list.'}
    switch ($mode) {
        'Play'    { & $player --theme $id --fps $Fps }
        'Cycle'   { & $player --cycle $Seconds --fps $Fps }
        'Set'     { & $settings apply $id }
        'Off'     { & $settings off }
        'Restore' { & $settings restore }
    }
    if ($LASTEXITCODE -ne 0) {throw "Ambient returned exit code $LASTEXITCODE."}
}
if ($Action -ne 'Menu') { Invoke-Scene $Action $Theme; exit 0 }
while ($true) {
    Write-Host "`nAMBIENT   /   $($gallery.Count) scenes" -ForegroundColor Cyan
    Write-Host '1  Play in this tab (Ctrl+C to exit)'
    Write-Host '2  Set background for CMD and Windows PowerShell'
    Write-Host "3  Cycle in this tab ($Seconds seconds each)"
    Write-Host '4  Turn off the background'
    Write-Host '5  Restore previous backgrounds'
    Write-Host '6  Read about a scene'
    Write-Host 'Q  Quit'
    $choice=Read-Host 'Option'
    if ($choice -eq 'Q' -or $null -eq $choice) {break}
    if ($choice -in '1','2','6') {
        $item=Choose-Theme
        if (!$item) {continue}
        Write-Host ("`n{0} / {1}" -f $item.Name,$item.Id) -ForegroundColor Cyan
        Write-Host $item.Notes
        if ($choice -eq '6') {continue}
        if ($choice -eq '1') {Invoke-Scene Play $item.Id} else {Invoke-Scene Set $item.Id}
    } elseif ($choice -eq '3') {Invoke-Scene Cycle}
    elseif ($choice -eq '4') {Invoke-Scene Off}
    elseif ($choice -eq '5') {Invoke-Scene Restore}
    else {Write-Host 'Enter 1-6 or Q.' -ForegroundColor Yellow}
}
