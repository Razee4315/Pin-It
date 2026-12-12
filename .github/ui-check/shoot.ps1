# Temporary: starts the installed PinIt in each language and photographs
# its window and its tray menu.
param([string]$Exe, [string]$Out)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'shot-lib.ps1') -Out $Out

foreach ($tag in 'en-US','zh-CN','es-ES','fr-FR','pt-BR','ru-RU','hi-IN','bn-BD','ar-SA','ur-PK') {
  $env:PINIT_LANG = $tag
  $p = Start-Process $Exe -PassThru
  Start-Sleep 5
  Shot "app-$tag-window"
  $hostWnd = [W]::FindWindow("PinItHost", $null)
  if ($hostWnd -ne [IntPtr]::Zero) {
    # What a right-click on the tray icon sends: WM_APP+1, anchor in wParam,
    # WM_CONTEXTMENU in lParam.
    $anchor = [IntPtr]((600 -shl 16) -bor 500)
    [W]::PostMessage($hostWnd, 0x8001, $anchor, [IntPtr]0x7B) | Out-Null
    Start-Sleep 2
    Shot "app-$tag-tray"
  } else {
    Write-Warning "PinIt's helper window not found for $tag"
  }
  Stop-Process -Id $p.Id -Force
  Start-Sleep 1
}
