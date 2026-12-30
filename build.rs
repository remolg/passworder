//! Exe dosyasına varlik/icon.ico simgesini gömer (LLVM-MinGW windres ile).
use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=varlik/icon.ico");
    let cikti = PathBuf::from(env::var("OUT_DIR").unwrap());
    let (rc, o) = (cikti.join("passworder.rc"), cikti.join("passworder.o"));
    let ico = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("varlik/icon.ico");
    fs::write(&rc, format!("1 ICON \"{}\"\n", ico.display().to_string().replace('\\', "/"))).unwrap();
    let tamam = Command::new("x86_64-w64-mingw32-windres").arg(&rc).arg("-o").arg(&o).status().is_ok_and(|s| s.success());
    if tamam {
        println!("cargo:rustc-link-arg-bins={}", o.display());
    } else {
        println!("cargo:warning=simge gomulemedi (windres bulunamadi)");
    }
}
