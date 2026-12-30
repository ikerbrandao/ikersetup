# Remove o Iker Setup instalado pelo install.ps1:
#   irm https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/uninstall.ps1 | iex
# Para desfazer tambem o que ele fez no computador, rode antes: ikersetup limpar
& {
    $ErrorActionPreference = 'Stop'
    $pasta = "$env:LOCALAPPDATA\IkerSetup\bin"
    if (-not (Test-Path "$pasta\ikersetup.exe")) {
        Write-Host 'O Iker Setup nao foi instalado pelo install.ps1. Se veio do winget: winget uninstall --id IkerBrandao.IkerSetup'
        return
    }

    # As teclas rodam de uma copia fora desta pasta e continuariam ligadas.
    & "$pasta\ikersetup.exe" teclas desligar
    Remove-Item $pasta -Recurse -Force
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
