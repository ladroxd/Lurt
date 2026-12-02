# Makes the npm package in target/npm: the files in npm/, Lurt.exe, the license and the
# version from Cargo.toml. Then publish it with `npm publish --access public ./target/npm`
# (the ./ matters: without it npm reads target/npm as a GitHub repository).
#
#   ./packaging/npm.ps1                        # uses target/release/Lurt.exe
#   ./packaging/npm.ps1 -Exe path/to/Lurt.exe
param([string]$Exe)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
if (-not $Exe) { $Exe = Join-Path $root "target/release/Lurt.exe" }
if (-not (Test-Path $Exe)) { throw "No ${Exe}: build it with cargo build --release, or pass -Exe" }

$version = (Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version = "(.*)"' |
    Select-Object -First 1).Matches.Groups[1].Value

$out = Join-Path $root "target/npm"
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
Copy-Item (Join-Path $root "npm") $out -Recurse
Copy-Item $Exe (Join-Path $out "Lurt.exe")
Copy-Item (Join-Path $root "LICENSE") $out

$json = Join-Path $out "package.json"
$package = Get-Content $json -Raw
$package = $package -replace '"version": "[^"]*"', "`"version`": `"$version`""
[IO.File]::WriteAllText($json, $package)

Write-Host "target/npm is $((Get-Content $json -Raw | ConvertFrom-Json).name) $version"
