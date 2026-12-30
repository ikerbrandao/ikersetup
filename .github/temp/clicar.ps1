Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$raiz = [System.Windows.Automation.AutomationElement]::RootElement
$todos = [System.Windows.Automation.Condition]::TrueCondition
for ($i = 0; $i -lt 20; $i++) {
  Start-Sleep 1
  $janela = $raiz.FindAll('Children', $todos) | ? { $_.Current.Name -match 'Settings|Configura' } | select -First 1
  if (-not $janela) { continue }
  $itens = $janela.FindAll('Descendants', $todos)
  $botao = $itens | ? { $_.Current.Name -match '^(Set default|Make Google Chrome)' -and $_.Current.ControlType.ProgrammaticName -match 'Button' } | select -First 1
  if ($botao) { break }
}
"janela: $($janela.Current.Name); botao: $($botao.Current.Name)"
$itens | ? { $_.Current.Name -match 'default' } | select -First 6 | % { "  $($_.Current.ControlType.ProgrammaticName): $($_.Current.Name)" }
if ($botao) { $botao.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); 'cliquei' }

Add-Type -Namespace W -Name A -MemberDefinition '[DllImport("shlwapi.dll", CharSet=CharSet.Unicode)] public static extern int AssocQueryStringW(int f, int s, string a, string e, System.Text.StringBuilder o, ref int n);'
function Assoc($f) { $b = New-Object System.Text.StringBuilder 256; $n = 256; $r = [W.A]::AssocQueryStringW($f, 20, 'https', $null, $b, [ref]$n); "$r '$b'" }
foreach ($i in 1..4) {
  Start-Sleep 1
  $k = 'HKCU:\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https'
  "UserChoice=$((Get-ItemProperty "$k\UserChoice" -ErrorAction Ignore).ProgId) Latest=$((Get-ItemProperty "$k\UserChoiceLatest\ProgId" -ErrorAction Ignore).ProgId) none=$(Assoc 0) protocolo=$(Assoc 0x1000)"
}
