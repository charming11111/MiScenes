$ErrorActionPreference='Stop';New-Item -Type Directory -Force .build\voices|Out-Null
Add-Type -AssemblyName System.Speech
foreach($item in @(
 @('zh','Microsoft Huihui Desktop','今天下午三点开会，编号七二五九，明天上午九点再确认。'),
 @('en','Microsoft Zira Desktop','Please open the test report in Windows. Check the microphone, then read back code A B C, seven two five nine.'),
 @('mix','Microsoft Huihui Desktop','请在 Windows 上打开 Codex，检查 USB 麦克风，版本 A B C 一二三。'),
 @('en2','Microsoft David Desktop','Six fresh sheets of paper. Test the quick brown fox, and the last word is finished.'))){
 $sp=[System.Speech.Synthesis.SpeechSynthesizer]::new()
 try{$sp.SelectVoice($item[1]);$sp.SetOutputToWaveFile("$PWD\.build\voices\$($item[0]).wav");$sp.Speak($item[2])}finally{$sp.Dispose()}
}
Get-ChildItem .build\voices|Select-Object Name,Length
