param([string]$InputPath, [string]$OutputPath)
$ErrorActionPreference = 'Stop'
$app = $null
$started = $false
try {
  $app = New-Object -ComObject Word.Application
  $started = $app.Documents.Count -eq 0
  if ($started) { $app.Visible = $false }
  $document = $app.Documents.Open($InputPath, $false, $true)
  try { $document.ExportAsFixedFormat($OutputPath, 17) } finally { $document.Close($false) }
} catch {
  [Console]::Error.WriteLine($_.Exception.Message)
  exit 1
} finally {
  if ($started -and $app -ne $null) { try { $app.Quit() } catch {} }
}
