# Builds everything a release needs into dist\:
#   Lurt.exe           what the installer installs (also the npm package and older updaters)
#   Lurt-Portable.exe  single file, writes nothing to the registry
#   LurtSetup.exe      Inno Setup installer
# and a .sha256 beside each. Needs Rust, the MSVC build tools and Inno Setup 6.
#
#   powershell -ExecutionPolicy Bypass -File packaging\build.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = 'Tls12'
$root = Split-Path $PSScriptRoot
Set-Location $root

$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (-not $cargo) { $cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe" }
$iscc = @(
    (Get-Command iscc -ErrorAction SilentlyContinue).Source
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 is not installed: https://jrsoftware.org/isdl.php' }

$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null

function Build($name, [string[]]$extra) {
    & $cargo build --release --locked @extra
    if ($LASTEXITCODE) { throw "cargo build failed for $name" }
    Copy-Item target\release\Lurt.exe (Join-Path $dist $name) -Force
    # The C runtime must be inside the exe: a clean PC doesn't have these.
    $bytes = [IO.File]::ReadAllBytes((Join-Path $dist $name))
    $text = [Text.Encoding]::ASCII.GetString($bytes)
    if ($text -match '(?i)(vcruntime|msvcp)\d+[_\d]*\.dll') { throw "$name still needs $($Matches[0])" }
}

Build 'Lurt-Portable.exe' @('--features', 'portable')
Build 'Lurt.exe' @()

# Microsoft's WebView2 installer, carried inside LurtSetup.exe for PCs without the runtime.
$bootstrapper = Join-Path $root 'target\MicrosoftEdgeWebview2Setup.exe'
Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $bootstrapper
$signature = Get-AuthenticodeSignature $bootstrapper
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {
    throw 'The WebView2 installer is not signed by Microsoft'
}

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
& $iscc /Qp "/DAppVersion=$version" "/DAppExe=$dist\Lurt.exe" "/DBootstrapper=$bootstrapper" "/DOutDir=$dist" packaging\installer.iss
if ($LASTEXITCODE) { throw 'Inno Setup failed' }

foreach ($name in 'Lurt.exe', 'Lurt-Portable.exe', 'LurtSetup.exe') {
    $hash = (Get-FileHash (Join-Path $dist $name) -Algorithm SHA256).Hash.ToLower()
    "$hash  $name" | Out-File -Encoding ascii (Join-Path $dist "$name.sha256")
}
Get-ChildItem $dist | Format-Table Name, Length
