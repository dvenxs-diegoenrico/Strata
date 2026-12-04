import { copyFileSync, mkdirSync, readdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const app = fileURLToPath(new URL("../", import.meta.url));
const cwd = resolve(app, "../..");
const destination = resolve(process.argv[2] ?? join(cwd, "dist", "strata-web"));
const cargo = process.env.STRATA_CARGO ?? "cargo";
const metadata = JSON.parse(execFileSync(cargo, ["metadata", "--locked", "--format-version=1"], { cwd, encoding: "utf8" }));
const runtime = metadata.packages.find((entry) => entry.name === "macroquad");
const windowing = metadata.packages.find((entry) => entry.name === "miniquad");
if (!runtime || !windowing) throw new Error("Cargo no encontró el runtime gráfico.");
execFileSync(cargo, ["build", "--locked", "--release", "-p", "strata-native", "--target", "wasm32-unknown-unknown"], { cwd, stdio: "inherit" });

mkdirSync(destination, { recursive: true });
for (const file of ["index.html", "host.mjs"]) {
  copyFileSync(join(app, "web", file), join(destination, file));
}
copyFileSync(join(metadata.target_directory, "wasm32-unknown-unknown", "release", "strata-native.wasm"), join(destination, "strata-native.wasm"));
copyFileSync(join(dirname(windowing.manifest_path), "js", "gl.js"), join(destination, "gl.js"));
const licenses = join(destination, "Licenses");
mkdirSync(licenses, { recursive: true });
for (const entry of [runtime, windowing]) {
  const folder = dirname(entry.manifest_path);
  for (const file of readdirSync(folder).filter((file) => /^(license|notice)([-_.]|$)/i.test(file))) {
    copyFileSync(join(folder, file), join(licenses, entry.name + "-" + file));
  }
}
copyFileSync(join(app, "assets", "OFL.txt"), join(licenses, "Atkinson-Hyperlegible-OFL.txt"));
console.log(destination);
