# Teste do ciclo inteiro numa maquina descartavel: finge que ela e de outra pessoa,
# aplica os itens, usa cada programa, limpa e confere que so ficou o que era do dono.
# REMOVE programas e dados: so roda no GitHub Actions.
param([Parameter(Mandatory)][string]$Lista)

if (-not $env:GITHUB_ACTIONS) { throw 'este teste apaga programas e dados; so roda no GitHub Actions' }
$itens = $Lista -split ' '
# Nas maquinas ARM do GitHub, o instalador do proprio Discord quebra no fim e abre uma
# janela de erro, que ninguem fecharia (o Discord fica instalado e abre).
if ($env:RUNNER_ARCH -eq 'ARM64') { $itens = @($itens | Where-Object { $_ -ne 'discord' }) }
$personalizar = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
$explorer = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
$areaDeTrabalho = [Environment]::GetFolderPath('Desktop')
$falhas = @()

function Conferir($nome, $ok) {
    Write-Host "$(if ($ok) { 'ok    ' } else { 'FALHOU' })  $nome"
    if (-not $ok) { $script:falhas += $nome }
}
function Pastas {
    Get-ChildItem $env:APPDATA, $env:LOCALAPPDATA, "$env:LOCALAPPDATA\Programs", "$env:LOCALAPPDATA\Microsoft\WinGet\Packages", $env:USERPROFILE, $areaDeTrabalho,
        $env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramData, "$env:APPDATA\Mozilla", "$env:LOCALAPPDATA\Mozilla",
        "$env:LOCALAPPDATA\Google", "$env:LOCALAPPDATA\Google\Chrome" -Force -ErrorAction Ignore | ForEach-Object FullName
}
function Novas($antes) { Pastas | Where-Object { $_ -notin $antes } }
function Valor($chave, $nome) { (Get-ItemProperty $chave -ErrorAction Ignore).$nome }

Write-Host '== a maquina do dono'
# O que ja vem na maquina de teste sai antes, para a instalacao ser de verdade.
$jaVem = @{ chrome = 'Google.Chrome'; gh = 'GitHub.cli'; epic = 'EpicGames.EpicGamesLauncher' }
$dados = @{ chrome = 'Google'; firefox = 'Mozilla'; epic = 'EpicGamesLauncher', 'Epic Games' }
foreach ($item in $itens) {
    if ($jaVem[$item]) {
        winget uninstall --exact --id $jaVem[$item] --silent --disable-interactivity --accept-source-agreements | Select-Object -Last 1
    }
    $desinstalador = "$env:ProgramFiles\Mozilla Firefox\uninstall\helper.exe"
    if ($item -eq 'firefox' -and (Test-Path $desinstalador)) {
        Start-Process $desinstalador -ArgumentList '/S'
        for ($i = 0; $i -lt 60 -and (Test-Path $desinstalador); $i++) { Start-Sleep 1 }
    }
    foreach ($pasta in $dados[$item]) {
        Remove-Item "$env:LOCALAPPDATA\$pasta", "$env:APPDATA\$pasta" -Recurse -Force -ErrorAction Ignore
    }
}
Remove-Item 'HKCU:\Software\Epic Games', 'HKCU:\Software\Valve\Steam' -Recurse -Force -ErrorAction Ignore
New-Item "$env:USERPROFILE\.codex" -ItemType Directory -Force | Out-Null
Set-Content "$env:USERPROFILE\.codex\do-dono.txt" 'nao apague'
New-Item $personalizar -Force -ErrorAction Ignore | Out-Null
Set-ItemProperty $personalizar AppsUseLightTheme 1 -Type DWord
Remove-ItemProperty $personalizar SystemUsesLightTheme -ErrorAction Ignore
Set-ItemProperty $explorer TaskbarAl 0 -Type DWord
cmdkey /generic:git:https://github.company.com /user:dono /pass:x | Out-Null
$antes = Pastas

Write-Host '== aplicar'
ikersetup aplicar @itens
Conferir 'aplicar terminou bem' ($LASTEXITCODE -eq 0)
if ('tema' -in $itens) { Conferir 'tema escuro' ((Valor $personalizar AppsUseLightTheme) -eq 0 -and (Valor $personalizar SystemUsesLightTheme) -eq 0) }

Write-Host '== usar'
cmdkey /generic:git:https://github.com /user:iker /pass:x | Out-Null
if ('steam' -in $itens) { reg add 'HKCU\Software\Valve\Steam' /v AutoLoginUser /d iker /f | Out-Null }
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User') + ";$env:LOCALAPPDATA\Microsoft\WinGet\Links"
$programas = @{
    chrome        = "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
    gh            = "$env:ProgramFiles\GitHub CLI\gh.exe"
    claude        = "$env:LOCALAPPDATA\AnthropicClaude\claude.exe"
    'claude-code' = "$env:LOCALAPPDATA\Microsoft\WinGet\Links\claude.exe"
    rscode        = "$env:LOCALAPPDATA\Programs\RSCode\rscode.exe"
    firefox       = "$env:ProgramFiles\Mozilla Firefox\firefox.exe"
    tor           = "$areaDeTrabalho\Tor Browser\Browser\firefox.exe"
    codex         = "$env:LOCALAPPDATA\Microsoft\WinGet\Links\codex.exe"
    steam         = "${env:ProgramFiles(x86)}\Steam\steam.exe"
    epic          = "${env:ProgramFiles(x86)}\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe", "$env:ProgramFiles\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe"
    discord       = "$env:LOCALAPPDATA\Discord\Update.exe"
    obs           = "$env:ProgramFiles\obs-studio\bin\64bit\obs64.exe"
}
$opcoes = @{ discord = '--processStart Discord.exe'; 'claude-code' = '-p oi'; codex = 'login status'; gh = 'config set editor notepad' }
foreach ($item in $itens | Where-Object { $programas[$_] }) {
    if ($item -eq 'rscode' -and $env:RUNNER_ARCH -eq 'ARM64') { continue }
    $exe = $programas[$item] | Where-Object { Test-Path $_ } | Select-Object -First 1
    Conferir "$item instalado" ([bool]$exe)
    if ($exe) {
        $extra = @{ WorkingDirectory = Split-Path $exe }
        if ($opcoes[$item]) { $extra.ArgumentList = $opcoes[$item] }
        Start-Process $exe @extra
    }
}
Start-Sleep 45
Write-Host 'abertos:' ((Get-Process | Where-Object ProcessName -match 'chrome|claude|rscode|firefox|tor$|codex|steam|epic|discord|obs' | ForEach-Object ProcessName | Select-Object -Unique) -join ', ')
Write-Host 'pastas novas:'; Novas $antes | ForEach-Object { Write-Host "   + $_" }

Write-Host '== limpar'
ikersetup limpar --sim
Conferir 'limpar terminou bem' ($LASTEXITCODE -eq 0)
Conferir 'nenhum desinstalador ainda rodando' (-not (Get-CimInstance Win32_Process | Where-Object ExecutablePath -match '~nsu'))

Write-Host '== conferir'
# Fora as vazias e as que so tem registro de instalacao, sem nada pessoal.
$nomes = @{
    chrome = 'chrome'; gh = 'github cli|gitconfig'; 'claude-code' = 'claude'; claude = 'claude|squirrel'; rscode = 'rscode|vscode'
    firefox = 'mozilla|firefox'; tor = 'tor browser'; codex = 'codex|ripgrep'; steam = 'steam'; epic = 'epic'; discord = 'discord|squirrel'; obs = 'obs-studio'
}
$dosProgramas = (@('ikersetup') + ($itens | ForEach-Object { $nomes[$_] } | Where-Object { $_ })) -join '|'
$semNadaPessoal = "$env:ProgramData\obs-studio", "$env:ProgramData\obs-studio-hook", "$env:ProgramData\Epic"
if (-not (Get-ChildItem "${env:ProgramFiles(x86)}\Epic Games" -Recurse -File -ErrorAction Ignore)) { $semNadaPessoal += "${env:ProgramFiles(x86)}\Epic Games" }
# Alguns desinstaladores ainda terminam de apagar os arquivos depois de devolver o controle.
for ($i = 0; $i -lt 30; $i++) {
    $sobrou = Novas $antes
    $deles = $sobrou | Where-Object { $_ -notin $semNadaPessoal -and (Split-Path $_ -Leaf) -match $dosProgramas }
    if (-not $deles) { break }
    Start-Sleep 2
}
Write-Host 'sobrou:'
foreach ($pasta in $sobrou) {
    Write-Host "   + $pasta"
    Get-ChildItem $pasta -Depth 3 -Force -ErrorAction Ignore | Select-Object -First 12 | ForEach-Object { Write-Host "       $($_.FullName)" }
}
Conferir 'nada dos programas sobrou' (-not $deles)
foreach ($chave in 'Valve\Steam', 'Epic Games') { Conferir "registro sem $chave" (-not (Test-Path "HKCU:\Software\$chave")) }
Conferir 'arquivo do dono intacto' (Test-Path "$env:USERPROFILE\.codex\do-dono.txt")
$credenciais = cmdkey /list | Out-String
Conferir 'credencial do dono intacta' ($credenciais -match 'github\.company\.com')
if ('gh' -in $itens) { Conferir 'credencial nossa apagada' ($credenciais -notmatch 'https://github\.com\s') }
if ('tema' -in $itens) {
    Conferir 'tema do dono de volta' ((Valor $personalizar AppsUseLightTheme) -eq 1 -and $null -eq (Valor $personalizar SystemUsesLightTheme))
    Conferir 'barra do dono de volta' ((Valor $explorer TaskbarAl) -eq 0)
}
Conferir 'teclas desligadas' ((ikersetup teclas status) -eq 'desligadas')
Conferir 'diario apagado' (-not (Test-Path 'HKCU:\Software\IkerSetup'))
if ($falhas) { throw "falhou: $($falhas -join '; ')" }
