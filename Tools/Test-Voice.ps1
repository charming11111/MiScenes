# Run after Build.ps1 from PowerShell on Windows x64.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
foreach ($flag in '--test','--test-routes','--test-cues','--check-local-cues') {
    $p = Start-Process "$root\App\MiVoice.exe" -WindowStyle Hidden -PassThru -Wait -ArgumentList $flag
    if ($p.ExitCode -ne 0) { throw "$flag failed ($($p.ExitCode))" }
    Write-Output "$flag OK"
}
$single = "$root\MiScenes-Single-0.11-beta.2-x64.exe"
if (Test-Path $single) {
    $p = Start-Process $single -WindowStyle Hidden -PassThru -Wait -ArgumentList '--verify'
    if ($p.ExitCode -ne 0) { throw 'Single-file verification failed' }
    Write-Output 'Single-file verification OK'
}
