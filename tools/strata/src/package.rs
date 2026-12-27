use serde::Deserialize;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{cargo, checked, Result};

/// The game every package carries: the Bevy one since part 7 (docs/BEVY_PORT.md).
const APP: &str = "apps/bevy";
const GAME: &str = "strata-bevy";
/// The lab in a browser: the simulation alone, for its web workers.
const WORKER: &str = "strata-lab-worker";
const FONT_LICENSE: &str = "assets/fonts/OFL.txt";
const WASM: &str = "wasm32-unknown-unknown";
/// The Cargo profile of what players download (`Cargo.toml`): slower to build, smaller to ship.
const PROFILE: &str = "dist";
/// The oldest wasm-opt whose output was seen to start in a browser. Version 108, the one Ubuntu
/// installs, exports the wrong table and the page stops before the game opens.
const WASM_OPT: u32 = 134;
/// What the web build asks of the browser, which `wasm-opt` has to be told.
const WASM_FEATURES: [&str; 6] = [
    "--enable-bulk-memory",
    "--enable-multivalue",
    "--enable-mutable-globals",
    "--enable-nontrapping-float-to-int",
    "--enable-reference-types",
    "--enable-sign-ext",
];

#[derive(Deserialize)]
struct Metadata {
    target_directory: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: PathBuf,
    source: Option<String>,
}

impl Package {
    fn root(&self) -> &Path {
        self.manifest_path
            .parent()
            .expect("package manifest directory")
    }
}

impl Metadata {
    fn read(repo: &Path) -> Result<Self> {
        let output = cargo(repo)
            .args(["metadata", "--locked", "--format-version", "1"])
            .output()?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
        }
        Ok(serde_json::from_slice(&output.stdout)?)
    }

    fn package(&self, name: &str) -> Result<&Package> {
        self.packages
            .iter()
            .find(|package| package.name == name)
            .ok_or_else(|| format!("Cargo no encontró {name}.").into())
    }
}

fn build(repo: &Path) -> Result {
    checked(cargo(repo).args(["build", "--profile", PROFILE, "--locked", "-p", GAME]))
}

/// The web build: the game for WebAssembly with the small `web` profile, then `wasm-bindgen` makes
/// the module the page loads (`strata.js` and `strata_bg.wasm`), next to `apps/bevy/web/index.html`.
pub fn web(repo: &Path, output: &Path) -> Result {
    let metadata = Metadata::read(repo)?;
    let bindgen = &metadata.package("wasm-bindgen")?.version;
    let installed = Command::new("wasm-bindgen")
        .arg("--version")
        .output()
        .ok()
        .filter(|found| found.status.success())
        .map(|found| String::from_utf8_lossy(&found.stdout).into_owned());
    match installed {
        Some(found) if found.split_whitespace().nth(1) == Some(bindgen.as_str()) => {}
        Some(found) => {
            return Err(format!(
                "Strata usa wasm-bindgen {bindgen} y encontré {}. Instala esa versión con: cargo install wasm-bindgen-cli --version {bindgen} --locked",
                found.trim()
            )
            .into())
        }
        None => {
            return Err(format!(
                "Falta wasm-bindgen. Instálalo con: cargo install wasm-bindgen-cli --version {bindgen} --locked"
            )
            .into())
        }
    }
    // The Bevy build needs no extra link flags, so stray ones from the environment stay out.
    checked(
        cargo(repo)
            .env("RUSTFLAGS", "")
            .args(["build", "--profile", "web", "--locked", "-p", GAME])
            .args(["-p", WORKER])
            .args(["--target", WASM]),
    )?;
    fs::create_dir_all(output)?;
    checked(
        Command::new("wasm-bindgen")
            .args(["--target", "web", "--no-typescript", "--out-name", "strata"])
            .args(["--remove-name-section", "--remove-producers-section"])
            .arg("--out-dir")
            .arg(output)
            .arg(
                metadata
                    .target_directory
                    .join(WASM)
                    .join("web")
                    .join(format!("{GAME}.wasm")),
            ),
    )?;
    optimize(&output.join("strata_bg.wasm"))?;
    for page in ["index.html", "taller.js"] {
        fs::copy(repo.join(APP).join("web").join(page), output.join(page))?;
    }
    // The lab's worker speaks in plain numbers and needs no bindings.
    fs::copy(
        metadata
            .target_directory
            .join(WASM)
            .join("web")
            .join(format!("{}.wasm", WORKER.replace('-', "_"))),
        output.join("taller.wasm"),
    )?;
    let licenses = output.join("Licenses");
    for dependency in metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some())
    {
        copy_licenses(dependency, &licenses)?;
    }
    fs::create_dir_all(&licenses)?;
    fs::copy(
        repo.join(FONT_LICENSE),
        licenses.join("Atkinson-Hyperlegible-OFL.txt"),
    )?;
    println!("{}", output.canonicalize()?.display());
    Ok(())
}

/// The number in "wasm-opt version 134 (version_134)".
fn wasm_opt_version(text: &str) -> Option<u32> {
    text.split_whitespace().find_map(|word| word.parse().ok())
}

/// Passes the module through Binaryen's `wasm-opt` when the machine has it. It is not required: the
/// game is the same without it, a little larger, and so it stays if this `wasm-opt` cannot read it.
fn optimize(module: &Path) -> Result {
    let size = |path: &Path| -> Result<f64> { Ok(fs::metadata(path)?.len() as f64 / 1e6) };
    let before = size(module)?;
    let found = Command::new("wasm-opt")
        .arg("--version")
        .output()
        .ok()
        .and_then(|found| wasm_opt_version(&String::from_utf8_lossy(&found.stdout)));
    if found.is_none_or(|version| version < WASM_OPT) {
        println!(
            "La versión web pesa {before:.1} MB. Con wasm-opt {WASM_OPT} o posterior (del paquete binaryen) pesaría \
             algo menos; no es necesario."
        );
        return Ok(());
    }
    println!("wasm-opt está reduciendo la versión web; tarda unos minutos.");
    let small = module.with_extension("opt");
    let done = Command::new("wasm-opt")
        .arg("-Os")
        .args(WASM_FEATURES)
        .arg(module)
        .arg("-o")
        .arg(&small)
        .status()?;
    if done.success() {
        fs::rename(&small, module)?;
        println!(
            "La versión web pasó de {before:.1} a {:.1} MB.",
            size(module)?
        );
    } else {
        // Nothing half written stays next to the game.
        let _ = fs::remove_file(&small);
        println!(
            "wasm-opt no pudo con esta versión web ({done}); se queda como estaba, {before:.1} MB."
        );
    }
    Ok(())
}

pub fn windows(repo: &Path, output: &Path, explicit_iscc: Option<&OsStr>) -> Result {
    if !cfg!(windows) {
        return Err("El empaquetado con Inno Setup requiere Windows.".into());
    }
    let metadata = Metadata::read(repo)?;
    build(repo)?;
    fs::create_dir_all(output)?;
    let notices = metadata.target_directory.join("strata-notices");
    for dependency in metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some())
    {
        copy_licenses(dependency, &notices)?;
    }
    let iscc = explicit_iscc
        .map(OsStr::to_os_string)
        .or_else(|| std::env::var_os("STRATA_ISCC"))
        .unwrap_or_else(|| OsString::from("ISCC.exe"));
    let version = &metadata.package(GAME)?.version;
    checked(
        Command::new(iscc)
            .arg(format!("/O{}", installer_path(&output.canonicalize()?)))
            .arg(format!("/DStrataVersion={version}"))
            .arg(format!(
                "/DStrataTarget={}",
                installer_path(&metadata.target_directory)
            ))
            .arg(installer_path(&repo.join(APP).join("packaging/strata.iss"))),
    )
}

fn installer_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    if let Some(network) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{network}")
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned()
    }
}

#[cfg(not(target_os = "macos"))]
pub fn mac(_: &Path, _: &Path) -> Result {
    Err("El empaquetado DMG requiere una Mac con las herramientas de Xcode.".into())
}

#[cfg(target_os = "macos")]
pub fn mac(repo: &Path, output: &Path) -> Result {
    use std::os::unix::fs::PermissionsExt;
    let metadata = Metadata::read(repo)?;
    build(repo)?;
    fs::create_dir_all(output)?;
    let version = &metadata.package(GAME)?.version;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let staging = std::env::temp_dir().join(format!("strata-{}-{nonce}", std::process::id()));
    fs::create_dir(&staging)?;
    struct Staging(PathBuf);
    impl Drop for Staging {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let staging = Staging(staging);
    let app = staging.0.join("Strata Demo.app");
    let contents = app.join("Contents");
    fs::create_dir_all(contents.join("MacOS"))?;
    let licenses = contents.join("Resources/Licenses");
    fs::create_dir_all(&licenses)?;
    let executable = contents.join(format!("MacOS/{GAME}"));
    fs::copy(
        metadata.target_directory.join(PROFILE).join(GAME),
        &executable,
    )?;
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755))?;
    fs::copy(
        repo.join(APP).join("packaging/Info.plist"),
        contents.join("Info.plist"),
    )?;
    fs::copy(
        repo.join(FONT_LICENSE),
        licenses.join("Atkinson-Hyperlegible-OFL.txt"),
    )?;
    for dependency in metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some())
    {
        copy_licenses(dependency, &licenses)?;
    }
    let mut sign = Command::new("codesign");
    sign.arg("--force");
    if let Some(id) = std::env::var_os("STRATA_SIGNING_IDENTITY") {
        sign.args(["--timestamp", "--options", "runtime", "--sign"])
            .arg(id);
    } else {
        sign.args(["--sign", "-"]);
    }
    checked(sign.arg(&app))?;
    let path = output.canonicalize()?.join(format!(
        "Strata-Demo-{version}-macOS-{}.dmg",
        std::env::consts::ARCH
    ));
    checked(
        Command::new("hdiutil")
            .args(["create", "-volname", "Strata Demo", "-srcfolder"])
            .arg(&staging.0)
            .args(["-format", "UDZO"])
            .arg(path),
    )
}

fn copy_licenses(package: &Package, licenses: &Path) -> Result {
    let location = licenses.join(format!("{}-{}", package.name, package.version));
    let prefixes: BTreeSet<_> = ["LICENSE", "LICENCE", "COPYRIGHT", "NOTICE", "COPYING"]
        .into_iter()
        .collect();
    for file in fs::read_dir(package.root())? {
        let file = file?;
        let name = file.file_name();
        let upper = name.to_string_lossy().to_ascii_uppercase();
        let prefix = upper.split(['.', '-', '_']).next().unwrap_or_default();
        if file.file_type()?.is_file() && prefixes.contains(prefix) {
            fs::create_dir_all(&location)?;
            fs::copy(file.path(), location.join(name))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_wasm_opt_is_told_from_a_new_one() {
        assert_eq!(wasm_opt_version("wasm-opt version 108"), Some(108));
        assert_eq!(
            wasm_opt_version("wasm-opt version 134 (version_134)\n"),
            Some(134)
        );
        assert_eq!(wasm_opt_version(""), None);
    }
}
