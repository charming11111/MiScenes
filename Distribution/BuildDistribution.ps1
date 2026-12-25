param([string]$Compiler='ISCC.exe')
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
Add-Type -AssemblyName System.IO.Compression.FileSystem
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /r:System.Web.Extensions.dll /win32icon:..\App\MiScenes-Fluent.ico /out:..\BindRemote.exe ..\Source\src\BindRemote.cs ..\Source\src\SetupWizard.cs
if($LASTEXITCODE){throw 'Wizard build failed'}
$csc="$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$root=(Resolve-Path ..).Path
$files=@(Get-ChildItem ..\App,..\Drivers -Recurse -File -Force)+@(Get-Item ..\BindRemote.exe,..\Guide.md)
$allowed='MiScenes.exe','MiVoice.exe','MiAuthor.exe','MiScenes-Fluent.ico','NAudio.dll','MiSbc.dll','scenes.json','require-binding','libsbc-LICENSE.txt','libsbc-NOTICE.txt','NAudio-LICENSE.txt','LICENSE.txt'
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
 $exe="..\MiScenes-Single-0.13-beta.4-x64.exe"
 & $csc @opts "/resource:$temp,files" "/out:$exe" Single.cs
 if($LASTEXITCODE){throw 'single'}
 $test=Start-Process $exe -ArgumentList '--verify' -PassThru -WindowStyle Hidden -Wait
 if($test.ExitCode){throw 'verify'}
 & $csc @opts /define:INSTALLED /out:MiScenesLauncher.exe Single.cs
 if($LASTEXITCODE){throw 'launcher'}
 & $Compiler /Qp MiScenes.iss
 if($LASTEXITCODE){throw 'installer'}
}finally{Remove-Item -LiteralPath $temp -ErrorAction SilentlyContinue}


