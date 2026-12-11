use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod art;
mod package;
mod serve;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const HELP: &str = "cargo strata <comando>
  jugar [opciones de Cargo]     Abre el juego (Bevy).
  clasico [opciones de Cargo]   Abre el juego anterior en macroquad, mientras exista.
  visor [opciones de Cargo]     Abre el juego anterior con el relieve 3D.
  vida [opciones de Cargo]      Abre el juego anterior directamente en el modo Vida.
  pruebas [opciones de Cargo]   Ejecuta las pruebas del workspace.
  simular [opciones]            Ejecuta la campaña sin interfaz.
  web [carpeta]                 Compila el juego para el navegador (WebGPU; necesita wasm-bindgen).
  servir [carpeta] [puerto]     Sirve la compilación web localmente.
  windows [salida] [ISCC.exe]   Crea el instalador con Inno Setup.
  mac [salida]                  Crea un DMG en macOS.
  arte list|validate            Lista o valida el contenido gráfico.
  arte build [salida]           Reconstruye los atlas a partir de sus PNG.
  arte generate [salida]        Genera todo el arte procedural desde las recetas.
  arte pack [salida]            Empaqueta hojas, mapas, LUT, escenas, layout, manifest e índice.
  arte palette [salida]         Regenera la paleta strata_core_v1.json.
  arte verify                   Comprueba que el generador reproduce los PNG guardados.";

fn main() -> ExitCode {
    if let Err(error) = run() {
        eprintln!("Strata: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run() -> Result {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (command, args) = args
        .split_first()
        .map_or(("ayuda", &[][..]), |(command, args)| {
            (command.to_str().unwrap_or(""), args)
        });
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    match command {
        "ayuda" | "--help" | "-h" => println!("{HELP}"),
        "clasico" | "visor" | "vida" => play(&repo, command, args)?,
        // `bevy` stays as another name for `jugar`, for whoever learned it during the port.
        "jugar" | "bevy" => checked(
            cargo(&repo)
                .args(["run", "--release", "--locked", "-p", "strata-bevy"])
                .args(args),
        )?,
        "pruebas" => checked(
            cargo(&repo)
                .args(["test", "--workspace", "--locked", "--release"])
                .args(args),
        )?,
        "simular" => checked(
            cargo(&repo)
                .args([
                    "run",
                    "--release",
                    "--locked",
                    "-p",
                    "strata-sim",
                    "--bin",
                    "strata-report",
                    "--",
                ])
                .args(args),
        )?,
        "web" if args.len() <= 1 => {
            package::web(&repo, &destination(&repo, args.first(), "dist/strata-web")?)?
        }
        "servir" if args.len() <= 2 => {
            let port = args
                .get(1)
                .map(|arg| arg.to_string_lossy().parse())
                .transpose()?
                .unwrap_or(8080);
            serve::run(&destination(&repo, args.first(), "dist/strata-web")?, port)?;
        }
        "windows" if args.len() <= 2 => package::windows(
            &repo,
            &destination(&repo, args.first(), "dist/windows")?,
            args.get(1).map(OsString::as_os_str),
        )?,
        "mac" if args.len() <= 1 => {
            package::mac(&repo, &destination(&repo, args.first(), "dist/macos")?)?
        }
        "arte" => match args {
            [action] if action == "list" => art::list(&repo)?,
            [action] if action == "validate" => art::validate(&repo)?,
            [action, output @ ..] if action == "build" && output.len() <= 1 => {
                art::rebuild(&repo, &destination(&repo, output.first(), "dist/art")?)?;
            }
            [action] if action == "verify" => art::verify(&repo)?,
            [action, output @ ..] if action == "generate" && output.len() <= 1 => {
                art::generate(
                    &repo,
                    &destination(&repo, output.first(), "dist/art-generated")?,
                )?;
            }
            [action, output @ ..] if action == "pack" && output.len() <= 1 => {
                art::pack(&repo, &destination(&repo, output.first(), "dist/art-packed")?)?;
            }
            [action, output @ ..] if action == "palette" && output.len() <= 1 => {
                art::palette(&repo, &destination(&repo, output.first(), "dist/art-palette")?)?;
            }
            _ => {
                return Err(
                    "Usa arte list, validate, verify, build [salida], generate [salida], pack [salida] o palette [salida]."
                        .into(),
                )
            }
        },
        _ => return Err(format!("Comando u opciones desconocidos.\n{HELP}").into()),
    }
    Ok(())
}

fn destination(repo: &Path, arg: Option<&OsString>, fallback: &str) -> Result<PathBuf> {
    Ok(match arg {
        Some(path) => env::current_dir()?.join(path),
        None => repo.join(fallback),
    })
}

fn play(repo: &Path, mode: &str, args: &[OsString]) -> Result {
    let separator = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let mut command = cargo(repo);
    command
        .args(["run", "--release", "--locked", "-p", "strata-native"])
        .args(&args[..separator]);
    let extra = match mode {
        "visor" => Some("--relieve"),
        "vida" => Some("--vida"),
        _ => None,
    };
    if let Some(flag) = extra {
        command.arg("--").arg(flag);
    } else if separator < args.len() {
        command.arg("--");
    }
    command.args(args.get(separator + 1..).unwrap_or_default());
    checked(&mut command)
}

fn cargo(repo: &Path) -> Command {
    let config = std::fs::read_to_string(repo.join(".strata.env")).ok();
    let local = |name: &str| {
        config
            .as_deref()?
            .lines()
            .filter_map(|line| line.split_once('='))
            .find_map(|(key, value)| {
                (key.trim() == name && !value.trim().is_empty())
                    .then(|| OsString::from(value.trim()))
            })
    };
    let program = env::var_os("STRATA_CARGO")
        .or_else(|| local("STRATA_CARGO"))
        .or_else(|| env::var_os("CARGO"))
        .unwrap_or_else(|| OsString::from("cargo"));
    let mut command = Command::new(program);
    for key in [
        "CARGO_HOME",
        "RUSTUP_HOME",
        "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS",
    ] {
        if env::var_os(key).is_none() {
            if let Some(value) = local(key) {
                command.env(key, value);
            }
        }
    }
    command.current_dir(repo);
    command
}

fn checked(command: &mut Command) -> Result {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{} terminó con {status}.",
            command.get_program().to_string_lossy()
        )
        .into())
    }
}
