use serde::Deserialize;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{cargo, checked, Result};

const APP: &str = "apps/native";
const WASM: &str = "wasm32-unknown-unknown";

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

fn build(repo: &Path, target: Option<&str>) -> Result {
    let mut command = cargo(repo);
    command.args(["build", "--release", "--locked", "-p", "strata-native"]);
    if let Some(target) = target {
        command.args(["--target", target]);
    }
    checked(&mut command)
}

pub fn web(repo: &Path, output: &Path) -> Result {
    let metadata = Metadata::read(repo)?;
    build(repo, Some(WASM))?;
    fs::create_dir_all(output)?;
    fs::copy(
        repo.join(APP).join("web/index.html"),
        output.join("index.html"),
    )?;
    fs::copy(
        metadata
            .target_directory
            .join(WASM)
            .join("release/strata-native.wasm"),
        output.join("strata-native.wasm"),
    )?;
    fs::copy(
        metadata.package("miniquad")?.root().join("js/gl.js"),
        output.join("gl.js"),
    )?;
    fs::copy(
        metadata
            .package("sapp-jsutils")?
            .root()
            .join("js/sapp_jsutils.js"),
        output.join("sapp_jsutils.js"),
    )?;
    fs::copy(
        repo.join("tools/strata/vendor/quad-storage.js"),
        output.join("quad-storage.js"),
    )?;
    let licenses = output.join("Licenses");
    for dependency in metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some())
    {
        copy_licenses(dependency, &licenses)?;
    }
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "ORIGEN.md"] {
        fs::copy(
            repo.join("tools/strata/vendor").join(name),
            licenses.join(format!("quad-storage-{name}")),
        )?;
    }
    fs::copy(
        repo.join(APP).join("assets/OFL.txt"),
        licenses.join("Atkinson-Hyperlegible-OFL.txt"),
    )?;
    println!("{}", output.canonicalize()?.display());
    Ok(())
}

pub fn windows(repo: &Path, output: &Path, explicit_iscc: Option<&OsStr>) -> Result {
    if !cfg!(windows) {
        return Err("El empaquetado con Inno Setup requiere Windows.".into());
    }
    let metadata = Metadata::read(repo)?;
    build(repo, None)?;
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
    let version = &metadata.package("strata-native")?.version;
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
    build(repo, None)?;
    fs::create_dir_all(output)?;
    let version = &metadata.package("strata-native")?.version;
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
    let executable = contents.join("MacOS/strata-native");
    fs::copy(
        metadata.target_directory.join("release/strata-native"),
        &executable,
    )?;
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o755))?;
    fs::copy(
        repo.join(APP).join("packaging/Info.plist"),
        contents.join("Info.plist"),
    )?;
    fs::copy(
        repo.join(APP).join("assets/OFL.txt"),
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
