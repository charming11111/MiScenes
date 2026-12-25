$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$lib='Source\.build\naudio\lib\net35\NAudio.dll'
if(!(Test-Path $lib)){
    New-Item -Type Directory Source\.build -Force|Out-Null
    Invoke-WebRequest 'https://api.nuget.org/v3-flatcontainer/naudio/1.10.0/naudio.1.10.0.nupkg' -OutFile Source\.build\naudio.zip -UseBasicParsing
    Expand-Archive Source\.build\naudio.zip Source\.build\naudio -Force
}
if((Get-FileHash $lib).Hash -ne 'BC4BACC3B8B28D898F1671B79F216CCA439F95EB60CD32D3E3ECAFBECAC42780'){throw 'NAudio DLL hash mismatch'}
foreach($script in Get-ChildItem Source\build*.ps1){
    $data = [IO.File]::ReadAllText($script.FullName,[Text.Encoding]::UTF8)
    if($data -match '[^\x00-\x7F]' -and $PSVersionTable.PSVersion.Major -lt 6 -and [IO.File]::ReadAllBytes($script.FullName)[0] -ne 239){throw 'Use PowerShell 7 for UTF-8 build scripts'}
}
& .\Source\build-all.ps1
Set-Location $PSScriptRoot
$rel='Source\.build\target\release'
foreach($name in 'MiScenes.exe','MiVoice.exe','MiSbc.dll','MiAuthor.exe','NAudio.dll','libsbc-LICENSE.txt'){Copy-Item "$rel\$name" App -Force}
Copy-Item "$rel\BindRemote.exe" . -Force
Copy-Item LICENSE App\LICENSE.txt -Force
Copy-Item Source\NAudio-LICENSE.txt App -Force
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /r:System.Web.Extensions.dll /win32icon:App\MiScenes-Fluent.ico /out:App\MiScenesUpdater.exe Source\src\Updater.cs
if($LASTEXITCODE){throw 'Updater build failed'}
Write-Host 'Build ready. Run BindRemote.exe, then App\MiScenes.exe.'
