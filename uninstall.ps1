# Remove o Iker Setup instalado pelo install.ps1:
#   irm https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/uninstall.ps1 | iex
# Para desfazer tambem o que ele fez no computador, rode antes: ikersetup limpar
& {
    $ErrorActionPreference = 'Stop'
    $pasta = "$env:LOCALAPPDATA\IkerSetup\bin"
    if (-not (Test-Path "$pasta\ikersetup.exe")) {
        Write-Host 'O Iker Setup nao foi instalado pelo install.ps1. Se veio do winget: winget uninstall "Iker Setup"'
        return
    }

    # As teclas rodam de uma copia fora desta pasta e continuariam ligadas.
    & "$pasta\ikersetup.exe" teclas desligar
    # O Windows ainda segura o executavel por um instante depois que ele termina.
    for ($i = 0; $i -lt 20 -and (Test-Path $pasta); $i++) {
        Remove-Item $pasta -Recurse -Force -ErrorAction SilentlyContinue
        if (Test-Path $pasta) { Start-Sleep -Milliseconds 250 }
    }
    if (Test-Path $pasta) { throw "nao consegui apagar $pasta; feche o ikersetup e tente de novo" }
    $base = Split-Path $pasta
    if (-not (Get-ChildItem $base -Force)) { Remove-Item $base }

    # Direto no registro para nao expandir as variaveis que ja existem no PATH.
    $ambiente = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    $path = $ambiente.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $novo = ($path -split ';' | Where-Object { $_ -ne $pasta }) -join ';'
    if ($novo -ne $path) {
        $ambiente.SetValue('Path', $novo, 'ExpandString')
        # Mexer em qualquer variavel por aqui avisa as janelas abertas da mudanca.
        [Environment]::SetEnvironmentVariable('IKERSETUP', $null, 'User')
    }
    $ambiente.Close()
    Write-Host 'Iker Setup removido.'
}
