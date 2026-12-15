# Zweck: Kontingentgesteuerte Windows-Aufgabe prüfen und installieren.
# Hardware: Windows-PC. Autor: Codex für Johann Gerner.
[CmdletBinding()]
param([switch]$Probelauf)
$ErrorActionPreference = 'Stop'
$taskName = 'leica-e57-konverter-kontingentautomatik'
$projectRoot = Split-Path -Parent $PSScriptRoot
$codexPath = (Get-Command codex -ErrorAction Stop).Source
$pythonPath = (Get-Command python -ErrorAction Stop).Source
$pythonwPath = Join-Path (Split-Path -Parent $pythonPath) 'pythonw.exe'
$runnerPath = Join-Path $PSScriptRoot 'local_automation.py'
$intervalMinutes = 5
$limitMinutes = 15
if (-not (Test-Path -LiteralPath $pythonwPath)) { throw 'pythonw.exe fehlt' }
& $pythonPath -m unittest discover -s $PSScriptRoot -p 'test_local_automation.py'
if ($LASTEXITCODE -ne 0) { throw 'Automatiktests fehlgeschlagen' }
& $pythonPath $runnerPath --codex $codexPath --dry-run
if ($LASTEXITCODE -ne 0) { throw 'Probelauf fehlgeschlagen' }
$dryRunPath = Join-Path $projectRoot 'automation/runtime/dry-run.json'
$dryRun = Get-Content -LiteralPath $dryRunPath -Raw -Encoding UTF8 | ConvertFrom-Json
if (-not $dryRun.dry_run) { throw 'Probelauf nicht bestätigt' }
$arguments = '"{0}" --codex "{1}"' -f $runnerPath, $codexPath
$action = New-ScheduledTaskAction -Execute $pythonwPath -Argument $arguments -WorkingDirectory $projectRoot
$trigger = New-ScheduledTaskTrigger -Once -At (Get-Date).AddMinutes($intervalMinutes) -RepetitionInterval (New-TimeSpan -Minutes $intervalMinutes)
$settings = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes $limitMinutes)
$userName = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name
$principal = New-ScheduledTaskPrincipal -UserId $userName -LogonType Interactive -RunLevel Limited
$task = New-ScheduledTask -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Description 'Kontingente alle 5 Minuten prüfen; ab 80 Prozent oder fehlenden Daten pausieren. Nur reguläre Resets, kleine Projektschritte.'
if ($Probelauf) {
    $task | Export-ScheduledTask | Set-Content -LiteralPath (Join-Path $projectRoot 'automation/runtime/task-preview.xml') -Encoding Unicode
    Write-Output "Probelauf abgeschlossen. Keine Aufgabe registriert: $taskName"
} else {
    if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue) { throw 'Aufgabe existiert bereits; keine ungeprüfte Überschreibung' }
    Register-ScheduledTask -TaskName $taskName -InputObject $task | Select-Object TaskName, State
    Get-ScheduledTaskInfo -TaskName $taskName | Select-Object NextRunTime, LastTaskResult
}
