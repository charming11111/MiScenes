$fw="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
& "$fw\csc.exe" /nologo /target:exe /optimize+ /codepage:65001 "/r:$fw\WPF\UIAutomationClient.dll" "/r:$fw\WPF\UIAutomationTypes.dll" "/r:$fw\WPF\WindowsBase.dll" "/out:.build\target\release\MiVoice.exe" /r:.build\naudio\lib\net35\NAudio.dll /r:System.Web.Extensions.dll /r:Microsoft.CSharp.dll src\Center.cs src\AppCatalog.cs src\FlowEditor.cs src\Actions.cs src\WindowSteps.cs src\MappingSearch.cs src\UniversalRules.cs src\Desktop.cs src\Flows.cs src\MiVoice.cs src\FieldVoice.cs src\TencentNav.cs src\OpenCode.cs src\VoicePlus.cs src\MicRoute.cs src\AudioBridge.cs src\MicApps.cs src\VoicePrivacy.cs src\VoiceRoute.cs src\Providers.cs src\VoiceHealth.cs src\MicTone.cs src\MiSbc.cs
if($LASTEXITCODE){throw "MiVoice build failed"}


Copy-Item .build\naudio\lib\net35\NAudio.dll .build\target\release -Force
