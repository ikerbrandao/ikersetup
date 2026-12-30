# Compila e monta em dist/ o zip da versao e os manifestos do winget que apontam
# para ele. Uso: scripts/empacotar.ps1 [-UrlBase <onde o zip vai ficar>]
param([string]$UrlBase)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Split-Path $PSScriptRoot)

$versao = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
if (-not $UrlBase) {
    $UrlBase = "https://github.com/ikerbrandao/ikersetup/releases/download/v$versao"
}
$nomeZip = 'ikersetup-windows-x64.zip'

cargo build --release --locked
Remove-Item dist -Recurse -Force -ErrorAction Ignore
New-Item dist/winget -ItemType Directory | Out-Null
Compress-Archive target/release/ikersetup.exe, target/release/ikersetup-keys.exe "dist/$nomeZip"

$sha256 = (Get-FileHash "dist/$nomeZip" -Algorithm SHA256).Hash
foreach ($modelo in Get-ChildItem winget/*.yaml) {
    (Get-Content $modelo -Raw -Encoding utf8).
        Replace('{{VERSAO}}', $versao).
        Replace('{{URL}}', "$UrlBase/$nomeZip").
        Replace('{{SHA256}}', $sha256) |
        Set-Content "dist/winget/$($modelo.Name)" -NoNewline -Encoding utf8
}
Write-Host "dist/$nomeZip  v$versao  $sha256"
