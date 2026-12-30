# Instala (ou atualiza) o Iker Setup sem depender do winget, e ja abre:
#   irm https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/install.ps1 | iex
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    $url = 'https://github.com/ikerbrandao/ikersetup/releases/latest/download/ikersetup-windows-x64.zip'
    $pasta = "$env:LOCALAPPDATA\IkerSetup\bin"
    $zip = "$env:TEMP\ikersetup.zip"

    Invoke-WebRequest $url -OutFile $zip -UseBasicParsing
    Expand-Archive $zip $pasta -Force
    Remove-Item $zip

    # Direto no registro para nao expandir as variaveis que ja existem no PATH.
    $ambiente = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    $path = $ambiente.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    if (($path -split ';') -notcontains $pasta) {
        $ambiente.SetValue('Path', "$path;$pasta".TrimStart(';'), 'ExpandString')
        # Mexer em qualquer variavel por aqui avisa as janelas abertas da mudanca.
        [Environment]::SetEnvironmentVariable('IKERSETUP', $null, 'User')
    }
    $ambiente.Close()
    if (($env:Path -split ';') -notcontains $pasta) { $env:Path += ";$pasta" }
}
ikersetup
