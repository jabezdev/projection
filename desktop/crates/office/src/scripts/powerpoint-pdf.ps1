param([string]$InputPath, [string]$OutputPath)
$ErrorActionPreference = 'Stop'
$app = $null
$started = $false
try {
  $app = New-Object -ComObject PowerPoint.Application
  $started = $app.Presentations.Count -eq 0
  $presentation = $app.Presentations.Open($InputPath, -1, 0, 0)
  try { $presentation.SaveAs($OutputPath, 32) } finally { $presentation.Close() }
} catch {
  [Console]::Error.WriteLine($_.Exception.Message)
  exit 1
} finally {
  if ($started -and $app -ne $null) { try { $app.Quit() } catch {} }
}
