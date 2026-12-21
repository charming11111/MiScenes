use std::path::PathBuf;
use std::process::Command;
fn run(cmd: &mut Command) {
    assert!(
        cmd.status().expect("Windows resource tools").success(),
        "{cmd:?}"
    );
}
fn main() {
    println!("cargo:rerun-if-changed=assets/MiScenes.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let res = out.join("app.res");
    let obj = out.join("app.obj");
    let zig = std::env::current_dir()
        .unwrap()
        .join(".build/kits/zig/ziglang/zig.exe");
    if zig.exists() {
        run(Command::new(zig)
            .current_dir("assets")
            .args(["rc", "/nologo", "/fo"])
            .arg(&res)
            .arg("app.rc"));
    } else {
        run(Command::new("rc.exe")
            .current_dir("assets")
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("app.rc"));
    }
    let cvt = PathBuf::from(std::env::var_os("WINDIR").unwrap())
        .join(r"Microsoft.NET\Framework64\v4.0.30319\cvtres.exe");
    run(Command::new(cvt)
        .args(["/nologo", "/machine:x64"])
        .arg(format!("/out:{}", obj.display()))
        .arg(res));
    println!("cargo:rustc-link-arg-bin=MiScenes={}", obj.display());
}
