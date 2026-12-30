param($arquivo)
$r = $Host.UI.RawUI; $p = $r.WindowPosition; $t = $r.WindowSize
$ret = New-Object System.Management.Automation.Host.Rectangle $p.X, $p.Y, ($p.X + $t.Width - 1), ($p.Y + $t.Height - 1)
$c = $r.GetBufferContents($ret)
$linhas = for ($y = 0; $y -lt $t.Height; $y++) { (-join (0..($t.Width - 1) | % { $c[$y, $_].Character })).TrimEnd() }
@("--- $arquivo  $($t.Width)x$($t.Height)") + $linhas | Set-Content $arquivo -Encoding UTF8
