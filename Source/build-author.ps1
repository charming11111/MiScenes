$fw="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
& "$fw\csc.exe" /nologo /target:exe /optimize+ /codepage:65001 "/r:$fw\WPF\UIAutomationClient.dll" "/r:$fw\WPF\UIAutomationTypes.dll" "/r:$fw\WPF\WindowsBase.dll" "/out:.build\target\release\MiAuthor.exe" src\MiAuthor.cs
if($LASTEXITCODE){throw "MiAuthor build failed"}
