$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
    $archive='vendor\sbc-2.2.tar.xz'
    if((Get-FileHash $archive).Hash -ne 'A1ADA76EF35E5AF9C2FBD063754DC9E37A8D989417C6EB1ECEBB089B1383AE9E'){throw 'Unexpected libsbc archive'}
    $out='.build\target\release'
    New-Item -ItemType Directory -Force $out|Out-Null
    tar -xf $archive -C .build
    if($LASTEXITCODE){throw 'libsbc extraction failed'}
    $d='.build\sbc-2.2\sbc'
    $zig=if(Test-Path '.build\kits\zig\ziglang\zig.exe'){'.build\kits\zig\ziglang\zig.exe'}else{'zig.exe'}
    # Windows x64 port: use portable encoder primitives (not used by the decoder)
    # and put Clang's alignment attributes on the fields. Keep the upstream archive intact.
    $prims=(Get-Content "$d\sbc_primitives.c" -Raw).Replace('sbc_init_primitives_x86(state);','/* MiScenes Windows port: no runtime CPU dispatch */')
    $code=(Get-Content "$d\sbc.c" -Raw) -replace 'struct SBC_ALIGNED (sbc_\w+) (\w+);','struct $1 $2 SBC_ALIGNED;'
    # LGPL 2.1 section 2(a): carry the modification notice in each generated source.
    $notice="/* Modified by MiScenes, 2026-12-22 (Windows port), 2026-12-27 (notice). See App/libsbc-NOTICE.txt. */"
    $prims="$notice`n$prims"
    $code="$notice`n$code"
    Set-Content .build\prims-win.c -Value $prims -Encoding ascii
    Set-Content .build\sbc-win.c -Value $code -Encoding ascii
    & $zig cc -target x86_64-windows-gnu -O2 -s -shared -fwrapv -include stdint.h -D__BYTE_ORDER=1234 -D__LITTLE_ENDIAN=1234 -D__BIG_ENDIAN=4321 -I $d src\msbc.c .build\sbc-win.c .build\prims-win.c -o "$out\MiSbc.dll"
    if($LASTEXITCODE){throw 'MiSbc build failed'}
    Copy-Item .build\sbc-2.2\COPYING.LIB "$out\libsbc-LICENSE.txt" -Force
} finally {Pop-Location}

