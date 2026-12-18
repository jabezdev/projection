param([string]$Path, [int]$Width, [int]$Height)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class PaltoWindow {
  [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] static extern int SetWindowLong(IntPtr h, int i, int v);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int cy, uint f);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  public static void Aware() { SetProcessDPIAware(); }
  public static void Plain(IntPtr h, int x, int y, int w, int cy) {
    int style = GetWindowLong(h, -16);
    SetWindowLong(h, -16, style & ~0x00C00000 & ~0x00040000);
    SetWindowPos(h, IntPtr.Zero, x, y, w, cy, 0x34);
  }
  public static string Title(IntPtr h) { var b = new StringBuilder(512); GetWindowText(h, b, 512); return b.ToString(); }
}
'@
function Emit([string]$text) { [Console]::Out.WriteLine($text); [Console]::Out.Flush() }
function Escape([string]$text) { $text.Replace('\', '\\').Replace('"', '\"') }
$app = $null
$presentation = $null
$view = $null
$started = $false
try {
  [PaltoWindow]::Aware()
  $app = New-Object -ComObject PowerPoint.Application
  $started = $app.Presentations.Count -eq 0
  $presentation = $app.Presentations.Open($Path, -1, 0, 0)
  $visible = @($presentation.Slides | Where-Object { $_.SlideShowTransition.Hidden -eq 0 } | ForEach-Object { $_.SlideIndex })
  $count = $visible.Count
  if ($count -eq 0) { throw 'Every slide in this deck is hidden' }
  $settings = $presentation.SlideShowSettings
  $settings.ShowType = 2
  $settings.ShowPresenterView = 0
  $settings.LoopUntilStopped = 0
  $settings.AdvanceMode = 1
  $show = $settings.Run()
  $handle = [IntPtr]$show.HWND
  [PaltoWindow]::Plain($handle, -20000, -20000, $Width, $Height)
  $view = $show.View
  $title = [PaltoWindow]::Title($handle)
  Emit ('{{"ready":true,"title":"{0}","count":{1},"slide":1}}' -f (Escape $title), $count)
  $done = $false
  while (-not $done -and $null -ne ($line = [Console]::In.ReadLine())) {
    $parts = $line.Trim().Split(' ')
    try {
      switch ($parts[0]) {
        'next' {
          $more = $true
          try { $more = $view.GetClickIndex() -lt $view.GetClickCount() } catch {}
          if ($view.CurrentShowPosition -lt $count -or $more) { $view.Next() }
        }
        'previous' { $view.Previous() }
        'first' { $view.GotoSlide($visible[0]) }
        'last' { $view.GotoSlide($visible[$count - 1]) }
        'goto' { $view.GotoSlide($visible[[Math]::Min([Math]::Max([int]$parts[1], 1), $count) - 1]) }
        'quit' { $done = $true }
      }
    } catch {}
    $slide = 0
    $ended = $false
    try { $slide = $view.CurrentShowPosition } catch { $ended = $true }
    if ($app.SlideShowWindows.Count -eq 0) { $ended = $true }
    Emit ('{{"slide":{0},"count":{1},"ended":{2}}}' -f $slide, $count, $ended.ToString().ToLower())
  }
} catch {
  Emit ('{{"error":"{0}"}}' -f (Escape $_.Exception.Message))
  exit 1
} finally {
  try { $view.Exit() } catch {}
  try { $presentation.Close() } catch {}
  if ($started) { try { $app.Quit() } catch {} }
}
