$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$env:CARGO_TARGET_DIR="$PSScriptRoot\.build\target"
cargo test --locked --bin MiScenes
if($LASTEXITCODE){throw 'Tests failed'}
cargo build --release --locked --bin MiScenes
if($LASTEXITCODE){throw 'Cargo failed'}
& .\build-voice.ps1
& .\build-author.ps1
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /codepage:65001 /r:System.Web.Extensions.dll /out:.build\target\release\BindRemote.exe src\BindRemote.cs src\SetupWizard.cs
if($LASTEXITCODE){throw 'Binder failed'}
& .\build-sbc.ps1
Copy-Item ..\App\scenes.json,..\App\require-binding .build\target\release -Force
Write-Host 'Build ready in Source\.build\target\release'


