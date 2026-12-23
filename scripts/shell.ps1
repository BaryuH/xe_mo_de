# Keep the commands available in this tab even if Terminal inherited an old PATH.
if (($env:Path -split ';') -notcontains $PSScriptRoot) {
    $env:Path = "$PSScriptRoot;$env:Path"
}
Write-Host 'Themes: xemode-menu   |   Next: xemode --n   |   Help: xemode --help' -ForegroundColor Cyan
