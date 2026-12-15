$ErrorActionPreference = "Stop"

$installDirectory = Split-Path -Parent $MyInvocation.MyCommand.Path
$startMenuDirectory = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Komtr"
$desktopShortcut = Join-Path ([Environment]::GetFolderPath("Desktop")) "Komtr.lnk"
$uninstallKeyPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Komtr"

if (Test-Path -LiteralPath $startMenuDirectory) {
    Remove-Item -LiteralPath $startMenuDirectory -Recurse -Force
}
if (Test-Path -LiteralPath $desktopShortcut) {
    Remove-Item -LiteralPath $desktopShortcut -Force
}
if (Test-Path -LiteralPath $uninstallKeyPath) {
    Remove-Item -LiteralPath $uninstallKeyPath -Recurse -Force
}

if ((Test-Path -LiteralPath $installDirectory) -and
    ((Split-Path -Leaf $installDirectory) -eq "Komtr") -and
    ((Split-Path -Leaf (Split-Path -Parent $installDirectory)) -eq "Programs")) {
    Remove-Item -LiteralPath $installDirectory -Recurse -Force
}
