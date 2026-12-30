Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$raiz = [System.Windows.Automation.AutomationElement]::RootElement
$todos = [System.Windows.Automation.Condition]::TrueCondition
for ($i = 0; $i -lt 20; $i++) {
  Start-Sleep 1
  $janela = $raiz.FindAll('Children', $todos) | ? { $_.Current.Name -match 'Settings|Configura' } | select -First 1
  if (-not $janela) { continue }
  $itens = $janela.FindAll('Descendants', $todos)
  $botao = $itens | ? { $_.Current.Name -match '^Set default' -and $_.Current.ControlType.ProgrammaticName -match 'Button' } | select -First 1
  if ($botao) { break }
}
"janela: $($janela.Current.Name); botao: $($botao.Current.Name)"
($itens | % { $_.Current.Name } | ? { $_ } | select -Unique -First 40) -join ' | '
if ($botao) { $botao.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); 'cliquei' }
