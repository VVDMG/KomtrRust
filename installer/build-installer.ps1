$ErrorActionPreference = "Stop"

$installerDirectory = $PSScriptRoot
$projectDirectory = Split-Path -Parent $installerDirectory
$applicationPath = Join-Path $projectDirectory "target\release\KomtrWindows.exe"
$iconGeneratorPath = Join-Path $installerDirectory "Create-KomtrIcon.ps1"
$iconWriterPath = Join-Path $installerDirectory "Set-ExecutableIcon.ps1"
$iconPath = Join-Path $installerDirectory "Komtr.ico"
$uninstallerPath = Join-Path $installerDirectory "Uninstall-Komtr.ps1"
$sourcePath = Join-Path $installerDirectory "Installer.cs"
$outputDirectory = Join-Path $projectDirectory "dist"
$outputPath = Join-Path $outputDirectory "KomtrSetup.exe"
$compilerPath = Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$windowsPowerShellPath = Join-Path $env:WINDIR "System32\WindowsPowerShell\v1.0\powershell.exe"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust/Cargo is not installed or is not on PATH."
}
if (-not (Test-Path -LiteralPath $iconGeneratorPath -PathType Leaf)) {
    throw "The Komtr icon generator is missing at $iconGeneratorPath."
}
if (-not (Test-Path -LiteralPath $iconWriterPath -PathType Leaf)) {
    throw "The Komtr executable icon writer is missing at $iconWriterPath."
}
if (-not (Test-Path -LiteralPath $windowsPowerShellPath -PathType Leaf)) {
    throw "Windows PowerShell 5.1 was not found at $windowsPowerShellPath."
}
if (-not (Test-Path -LiteralPath $uninstallerPath -PathType Leaf)) {
    throw "The uninstaller source is missing at $uninstallerPath."
}
if (-not (Test-Path -LiteralPath $sourcePath -PathType Leaf)) {
    throw "The setup source is missing at $sourcePath."
}
if (-not (Test-Path -LiteralPath $compilerPath -PathType Leaf)) {
    throw "The Windows .NET Framework C# compiler was not found at $compilerPath."
}

& $windowsPowerShellPath -NoProfile -ExecutionPolicy Bypass -File $iconGeneratorPath
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $iconPath -PathType Leaf)) {
    throw "The Komtr icon generator failed. Exit code: $LASTEXITCODE"
}

Write-Host "Building the Rust application..."
cargo build --release
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $applicationPath -PathType Leaf)) {
    throw "The Rust application build failed. Exit code: $LASTEXITCODE"
}

& $windowsPowerShellPath -NoProfile -ExecutionPolicy Bypass -File $iconWriterPath -ExecutablePath $applicationPath -IconPath $iconPath
if ($LASTEXITCODE -ne 0) {
    throw "Could not embed the Komtr icon into the Rust executable. Exit code: $LASTEXITCODE"
}

$versionLine = Select-String -Path (Join-Path $projectDirectory "Cargo.toml") -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
$appVersion = if ($versionLine) { $versionLine.Matches[0].Groups[1].Value } else { "1.0.0" }
$installerVersionLine = Select-String -Path $sourcePath -Pattern 'private const string AppVersion = "([^"]+)"' | Select-Object -First 1
$installerVersion = if ($installerVersionLine) { $installerVersionLine.Matches[0].Groups[1].Value } else { $null }
if ($installerVersion -ne $appVersion) {
    throw "Installer version ($installerVersion) does not match Cargo.toml version ($appVersion). Update AppVersion in Installer.cs first."
}

New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null
if (Test-Path -LiteralPath $outputPath) {
    Remove-Item -LiteralPath $outputPath -Force
}

$compilerArguments = @(
    "/nologo"
    "/target:winexe"
    "/platform:x64"
    "/optimize+"
    "/out:$outputPath"
    "/win32icon:$iconPath"
    "/reference:System.dll"
    "/reference:System.Drawing.dll"
    "/reference:System.Windows.Forms.dll"
    "/resource:$applicationPath,KomtrWindows.exe"
    "/resource:$iconPath,Komtr.ico"
    "/resource:$uninstallerPath,Uninstall-Komtr.ps1"
    $sourcePath
)

& $compilerPath @compilerArguments
if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $outputPath -PathType Leaf)) {
    throw "The C# setup bootstrapper failed to compile. Exit code: $LASTEXITCODE"
}

$size = (Get-Item -LiteralPath $outputPath).Length
Write-Host "Installer complete: $outputPath"
Write-Host "Version: $appVersion"
Write-Host ("Size: {0:N2} MiB ({1:N2} MB, {2:N0} bytes)" -f ($size / 1MB), ($size / 1000000), $size)
