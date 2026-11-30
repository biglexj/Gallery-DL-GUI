#!/usr/bin/env bun
import { publishRelease } from "../../Scripts/releases/aurora-publisher.ts";
import { existsSync, readFileSync } from "node:fs";
import { resolve, join } from "node:path";

const root = resolve(import.meta.dir, "..");

function readAppVersion(): string {
    const cargoTomlPath = join(root, "Cargo.toml");
    if (!existsSync(cargoTomlPath)) {
        throw new Error("No se encontró Cargo.toml en la raíz del repositorio.");
    }
    const content = readFileSync(cargoTomlPath, "utf-8");
    const m = content.match(/^version\s*=\s*"(\d+\.\d+\.\d+)"/m);
    if (!m) {
        throw new Error("No se pudo leer la versión SemVer en Cargo.toml.");
    }
    return m[1];
}

function semverToVersionCode(version: string): number {
    const [major, minor, patch] = version.split(".").map((part) => Number.parseInt(part, 10));
    return major * 10000 + minor * 100 + patch;
}

const appVersion = readAppVersion();
const versionCode = semverToVersionCode(appVersion);
const appName = "Gallery-DL GUI";
const repository = "biglexj/Gallery-DL-GUI";
const releaseCommand = [
    "powershell",
    "-NoProfile",
    "-ExecutionPolicy",
    "Bypass",
    "-File",
    "./scripts/release/build-release.ps1",
    "-LocalOnly",
];

const help = `Gallery-DL GUI · mise <dev|build|check|test|release|publish> [opciones]
  dev      Ejecutar en modo desarrollo (Rust + GPUI desde src/).
  build    Compilar ejecutable de escritorio release (target/release/gallery-dl-gui.exe).
  check    Verificar el código Rust sin generar artefactos.
  test     Ejecutar las pruebas unitarias de Cargo.
  release  Generar binario portable e instalador oficial Inno Setup en release/.
  publish  [github|all] Publicar en GitHub Releases y sincronizar ficha en Aurora.
  --plan   Mostrar los comandos o el plan sin ejecutar acciones ni escribir.
  --check  Para publish: verificar requisitos locales y remotos en solo lectura.

Ejemplos:
  mise dev
  mise dev --plan
  mise build --plan
  mise check
  mise test
  mise release --plan
  mise publish --plan
  mise publish github --plan
  mise publish --check
`;

async function runCmd(cmd: string[]): Promise<number> {
    const env = { ...process.env };
    if (cmd[0]?.toLowerCase().startsWith("powershell") && env.PSModulePath) {
        env.PSModulePath = env.PSModulePath
            .split(";")
            .filter((p) => !/\\PowerShell\\Modules$|microsoft\.powershell_/i.test(p.trim()))
            .join(";");
    }
    const child = Bun.spawn(cmd, {
        cwd: root,
        env,
        stdin: "inherit",
        stdout: "inherit",
        stderr: "inherit",
    });
    return (await child.exited) ?? 0;
}

export async function main(args = Bun.argv.slice(2)): Promise<number> {
    const [action, ...rest] = args;
    if (!action || action === "--help" || rest.includes("--help")) {
        console.log(help);
        return 0;
    }

    const isPlan = rest.includes("--plan");
    const positional = rest.filter((arg) => !arg.startsWith("-"));
    const variant = positional[0]?.toLowerCase();

    if (["compose", "kotlin", "kmp", "legacy"].includes(variant ?? "")) {
        throw new Error("La interfaz Kotlin/Compose se conserva en la rama histórica v-kmp.");
    }

    if (["dev", "build", "check", "test"].includes(action)) {
        const subcmd = action === "dev" ? "run" : action;
        const cmd = [
            "cargo",
            subcmd,
            ...(action === "build" || rest.includes("--release") ? ["--release"] : []),
            ...(rest.includes("--locked") ? ["--locked"] : []),
        ];
        console.log(`${action} ${appName} · ${cmd.join(" ")}`);
        return isPlan ? 0 : runCmd(cmd);
    }

    if (action === "release") {
        console.log(`release ${appName} · ${releaseCommand.join(" ")}`);
        return isPlan ? 0 : runCmd(releaseCommand);
    }

    if (action === "publish") {
        const escaped = appVersion.replaceAll(".", "\\.");
        return publishRelease(
            {
                slug: "gallery-dl-gui",
                appName,
                repository,
                version: appVersion,
                versionCode,
                projectRoot: root,
                primaryAssetPattern: new RegExp(`^GalleryDL-GUI-Setup-${escaped}\\.exe$`, "i"),
                build: async (plan) => (plan ? 0 : runCmd(releaseCommand)),
            },
            rest,
        );
    }

    throw new Error(`Acción desconocida: ${action}. Usa mise dev, build, check, test, release o publish.`);
}

if (import.meta.main) {
    const args = process.env.MISE_TASK_NAME
        ? [process.env.MISE_TASK_NAME, ...Bun.argv.slice(2)]
        : Bun.argv.slice(2);
    try {
        process.exit(await main(args));
    } catch (err: any) {
        console.error(err?.message ?? err);
        process.exit(1);
    }
}
