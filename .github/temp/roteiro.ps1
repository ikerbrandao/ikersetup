Add-Type -AssemblyName System.Windows.Forms
function Ler($n) { Start-Sleep -Milliseconds 700; powershell -NoProfile -NonInteractive -File .github/temp/ler-console.ps1 "tela-$n.txt" }
Add-Type -Namespace W -Name U -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, System.Text.StringBuilder s, int n);'
function Foco { $b = New-Object System.Text.StringBuilder 200; [void][W.U]::GetWindowText([W.U]::GetForegroundWindow(), $b, 200); "foco: '$b'" | Add-Content tela-0-foco.txt -Encoding UTF8 }
$Host.UI.RawUI.WindowTitle = 'IkerRoteiro'
Foco
[void](New-Object -ComObject WScript.Shell).AppActivate('IkerRoteiro'); Start-Sleep 1
Foco
function Teclar($k) { [System.Windows.Forms.SendKeys]::SendWait($k); Start-Sleep -Milliseconds 300 }
function Pares { (Get-ItemProperty HKCU:\Software\IkerSetup -ErrorAction Ignore).Pares }
$p = Start-Process ikersetup -NoNewWindow -PassThru
Start-Sleep 2; Ler 1-menu
Teclar '{DOWN}'; Teclar ' '; Ler 2-barra-desmarcada
Teclar 't'; Ler 3-teclas
Teclar '{DOWN}'; Teclar ' '; Ler 4-sem-parenteses
"pares salvos: $(Pares)" | Set-Content tela-5-registro.txt -Encoding UTF8
Teclar ' '; Teclar '{UP}'; Teclar ' '; Ler 6-desligadas
"arquivo existe: $(Test-Path $env:LOCALAPPDATA\IkerSetup\ikersetup-keys.exe)" | Add-Content tela-5-registro.txt -Encoding UTF8
Teclar ' '; Ler 7-religadas
Teclar '{ESC}'; Teclar '{ESC}'; Start-Sleep 1
"saiu: $($p.HasExited)" | Add-Content tela-5-registro.txt -Encoding UTF8
Start-Process ikersetup -ArgumentList 'aplicar', 'chrome-padrao' -NoNewWindow -Wait
Ler 8-chrome
