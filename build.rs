//! Embeds the app icon and version details into the Windows .exe.
//!
//! MSVC builds (the official releases) use the `winresource` crate. GNU builds
//! call `windres` directly: `winresource` passes the project folder to windres
//! as an include path, and windres's preprocessor splits that path at spaces.

use std::path::PathBuf;

const PRODUCT: &str = "Open Parakeet";
const DESCRIPTION: &str = "Open Parakeet - floating AI interview copilot";
const COPYRIGHT: &str = "Copyright (c) 2026 Abhishek764. MIT License.";

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default().replace('\\', "/");
    let icon = format!("{dir}/assets/brand/icon.ico");
    let result = if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        windres_gnu(&icon)
    } else {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(&icon)
            .set("ProductName", PRODUCT)
            .set("FileDescription", DESCRIPTION)
            .set("LegalCopyright", COPYRIGHT);
        res.compile().map_err(|e| e.to_string())
    };
    // Never fail the build over the icon: without a resource compiler the
    // .exe just keeps the default icon.
    if let Err(e) = result {
        println!("cargo:warning=app icon not embedded: {e}");
    }
}

fn windres_gnu(icon: &str) -> Result<(), String> {
    let out = PathBuf::from(std::env::var("OUT_DIR").map_err(|e| e.to_string())?);
    let version = env!("CARGO_PKG_VERSION");
    let nums: Vec<&str> = version.split(['.', '-']).take(3).collect();
    let v = format!("{},{},{},0", nums.first().unwrap_or(&"0"), nums.get(1).unwrap_or(&"0"), nums.get(2).unwrap_or(&"0"));
    let rc = format!(
        "#pragma code_page(65001)\n\
         1 ICON \"{icon}\"\n\
         1 VERSIONINFO\nFILEVERSION {v}\nPRODUCTVERSION {v}\nFILEOS 0x40004\nFILETYPE 0x1\n\
         BEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n  BLOCK \"040904b0\"\n  BEGIN\n\
         VALUE \"ProductName\", \"{PRODUCT}\"\n\
         VALUE \"FileDescription\", \"{DESCRIPTION}\"\n\
         VALUE \"LegalCopyright\", \"{COPYRIGHT}\"\n\
         VALUE \"FileVersion\", \"{version}\"\n\
         VALUE \"ProductVersion\", \"{version}\"\n\
         END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n  VALUE \"Translation\", 0x409, 1200\n END\nEND\n"
    );
    let rc_path = out.join("app.rc");
    let obj = out.join("app_res.o");
    std::fs::write(&rc_path, rc).map_err(|e| e.to_string())?;
    let windres = std::env::var("WINDRES").unwrap_or_else(|_| "windres".into());
    let status = std::process::Command::new(&windres)
        .args(["--target", "pe-x86-64"])
        .arg(&rc_path)
        .arg(&obj)
        .status()
        .map_err(|e| format!("{windres}: {e}"))?;
    if !status.success() {
        return Err(format!("{windres} failed"));
    }
    // Link the object directly (inside an archive the linker would drop it).
    println!("cargo:rustc-link-arg-bins={}", obj.display());
    Ok(())
}
