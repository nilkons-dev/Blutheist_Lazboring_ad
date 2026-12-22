use std::{env, fs, path::{Path, PathBuf}, process::Command};

fn main() {
    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new().embed_resources(slint_build::EmbedResourcesKind::EmbedFiles),
    ).expect("Slint compilation failed");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=android/java");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("classes.dex");
    // Always produce the file so `include_bytes!` works on every target.
    let ok = env::var("TARGET").map(|t| t.contains("android")).unwrap_or(false) && build_dex(&out);
    println!("cargo:rerun-if-env-changed=LAZBORING_REQUIRE_DEX");
    if !ok {
        // CI sets this so an APK without sensors or GPS can never pass silently.
        if env::var_os("LAZBORING_REQUIRE_DEX").is_some() && env::var("TARGET").is_ok_and(|t| t.contains("android")) {
            panic!("Java bridge dex was not built (see the warnings above)");
        }
        let _ = fs::write(&out, b"");
    }
}

/// Compile the tiny Java GPS bridge into a dex. Best effort: when the Android SDK is
/// missing the app still builds, and the GPS bike-ride feature reports "unavailable".
fn build_dex(out: &Path) -> bool {
    let Some(sdk) = env::var_os("ANDROID_HOME").or_else(|| env::var_os("ANDROID_SDK_ROOT")) else {
        println!("cargo:warning=ANDROID_HOME not set: GPS bridge not built");
        return false;
    };
    let sdk = PathBuf::from(sdk);
    let newest = |dir: PathBuf| -> Option<PathBuf> {
        let mut v: Vec<PathBuf> = fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).collect();
        v.sort();
        v.pop()
    };
    let jar = match env::var_os("ANDROID_JAR") {
        Some(j) => PathBuf::from(j),
        None => match newest(sdk.join("platforms")) {
            Some(p) => p.join("android.jar"),
            None => return false,
        },
    };
    let Some(tools) = newest(sdk.join("build-tools")) else { return false };
    let d8 = tools.join(if cfg!(windows) { "d8.bat" } else { "d8" });
    let work = out.parent().unwrap().join("gps-classes");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    let dir = "android/java/dev/nilkons/lazboring";
    let srcs = [format!("{dir}/GpsBridge.java"), format!("{dir}/SensorBridge.java")];
    let javac = Command::new("javac")
        .args(["-source", "8", "-target", "8", "-encoding", "UTF-8", "-cp"])
        .arg(&jar).arg("-d").arg(&work).args(&srcs).output();
    match javac {
        Ok(o) if o.status.success() => {}
        Ok(o) => { println!("cargo:warning=javac failed: {}", String::from_utf8_lossy(&o.stderr).replace('\n', " ")); return false }
        Err(e) => { println!("cargo:warning=javac not found: {e}"); return false }
    }
    let classes = work.join("dev/nilkons/lazboring");
    let dexdir = work.join("dex");
    fs::create_dir_all(&dexdir).unwrap();
    let r = Command::new(d8).arg("--lib").arg(&jar).arg("--min-api").arg("26")
        .arg("--output").arg(&dexdir).args([classes.join("GpsBridge.class"), classes.join("SensorBridge.class")]).output();
    match r {
        Ok(o) if o.status.success() => fs::copy(dexdir.join("classes.dex"), out).is_ok(),
        Ok(o) => { println!("cargo:warning=d8 failed: {}", String::from_utf8_lossy(&o.stderr).replace('\n', " ")); false }
        Err(e) => { println!("cargo:warning=d8 not found: {e}"); false }
    }
}
