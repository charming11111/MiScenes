param([string]$Compiler='ISCC.exe')
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
Add-Type -AssemblyName System.IO.Compression.FileSystem
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /r:System.Web.Extensions.dll /win32icon:..\App\MiScenes-Fluent.ico /out:..\BindRemote.exe ..\Source\src\BindRemote.cs ..\Source\src\SetupWizard.cs
if($LASTEXITCODE){throw 'Wizard build failed'}
$csc="$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $csc /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /r:System.Web.Extensions.dll /win32icon:..\App\MiScenes-Fluent.ico /out:..\App\MiScenesUpdater.exe ..\Source\src\Updater.cs
if($LASTEXITCODE){throw 'Updater build failed'}
$root=(Resolve-Path ..).Path
# Existing Delta1 clients already fetch libsbc-NOTICE.txt. Keep the full
# privacy notice and attribution in this module for offline and upgrade users.
$notice=Get-Content ..\App\libsbc-NOTICE.txt -Raw -Encoding UTF8
$privacy=Get-Content ..\PRIVACY.txt -Raw -Encoding UTF8
if(!$privacy.Trim() -or !$notice.StartsWith($privacy.Trim()) -or !$notice.Contains('Quarbor') -or !$notice.Contains('Microsoft Corporation') -or !$notice.Contains('LGPL-2.1-or-later')){throw 'Refresh App/libsbc-NOTICE.txt before packaging'}
Copy-Item ..\LICENSE ..\App\LICENSE.txt -Force
Copy-Item ..\Source\NAudio-LICENSE.txt ..\App\NAudio-LICENSE.txt -Force
$files=@(Get-ChildItem ..\App,..\Drivers -Recurse -File -Force)+@(Get-Item ..\BindRemote.exe,..\Guide.md)
$allowed='MiScenesUpdater.exe','MiScenes.exe','MiVoice.exe','MiAuthor.exe','MiScenes-Fluent.ico','NAudio.dll','MiSbc.dll','scenes.json','require-binding','libsbc-LICENSE.txt','libsbc-NOTICE.txt','NAudio-LICENSE.txt','LICENSE.txt'
foreach($f in Get-ChildItem ..\App -Force){if($f.Name -notin $allowed){throw "Unexpected file $f"}}
foreach($n in $allowed){if(!(Test-Path "..\App\$n")){throw $n}}
foreach($f in Get-ChildItem ..\Drivers\Quarbor\*.exe,..\Drivers\Quarbor\*.cat){if((Get-AuthenticodeSignature $f.FullName).Status -ne 'Valid'){throw $f.Name}}
$temp=Join-Path $env:TEMP ([guid]::NewGuid().ToString()+'.zip')
try{
 $zip=[IO.Compression.ZipFile]::Open($temp,'Create')
 try{foreach($f in $files){
 $name=$f.FullName.Substring($root.Length+1).Replace('\','/')
 [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$f.FullName,$name)|Out-Null
 }}finally{$zip.Dispose()}
 $opts='/nologo','/target:winexe','/platform:x64','/optimize+','/codepage:65001','/r:System.IO.Compression.dll','/win32icon:..\App\MiScenes-Fluent.ico'
 $exe="..\MiScenes-Single-0.14-beta.5-x64.exe"
 & $csc @opts "/resource:$temp,files" "/out:$exe" Single.cs
 if($LASTEXITCODE){throw 'single'}
 $test=Start-Process $exe -ArgumentList '--verify' -PassThru -WindowStyle Hidden -Wait
 if($test.ExitCode){throw 'verify'}
 & $csc @opts /define:INSTALLED /out:MiScenesLauncher.exe Single.cs
 if($LASTEXITCODE){throw 'launcher'}
 & $Compiler /Qp MiScenes.iss
 if($LASTEXITCODE){throw 'installer'}
 # Publish these files with both full packages on the same GitHub release.
 $delta=Join-Path $root 'Source\.build\Delta1'
 New-Item -ItemType Directory -Path $delta -Force|Out-Null
 foreach($name in $allowed){
   if($name -in 'MiScenesUpdater.exe','scenes.json','require-binding'){continue}
   Copy-Item -LiteralPath (Join-Path "$root\App" $name) -Destination (Join-Path $delta "MiScenes-Delta1-$name.bin") -Force
 }
}finally{Remove-Item -LiteralPath $temp -ErrorAction SilentlyContinue}


