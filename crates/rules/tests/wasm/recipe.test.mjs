// The recipe of Rollway's WebAssembly modules, crates/rules/build-wasm.sh,
// held to its tools' pins (tools-at-their-pinned-versions): each case runs a
// copy of the script in a scratch tree of its own, whose pins the case writes,
// with stand-ins first on PATH for bun, wasm-bindgen and cargo, and a stand-in
// for binaryen's package in ROLLWAY_BINARYEN. The stand-in for cargo logs what
// it is asked and fails, so a case shows whether the script reached the build.

import { afterEach, describe, expect, test } from "bun:test";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const scripts = join(import.meta.dir, "..", "..");

/** The scratch folders of the case that runs. */
const scratches = [];
afterEach(() => {
  for (const folder of scratches.splice(0)) {
    rmSync(folder, { recursive: true, force: true });
  }
});

/** A scratch folder that holds `files`, each by its path, a script executable. */
function scratch(files) {
  const base = process.env.SLUICE_TMP || process.env.TMPDIR || tmpdir();
  const folder = realpathSync(mkdtempSync(join(base, "recipe-")));
  scratches.push(folder);
  for (const [path, text] of Object.entries(files)) {
    const file = join(folder, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    if (text.startsWith("#!")) {
      chmodSync(file, 0o755);
    }
  }
  return folder;
}

/** Runs `sh <script> <args>` in the tree `tree`, with its stand-ins first on PATH. */
function run(tree, script, args) {
  const ran = Bun.spawnSync(["sh", script, ...args], {
    cwd: tree,
    env: {
      PATH: `${join(tree, "stand-ins")}:${process.env.PATH}`,
      HOME: join(tree, "home"),
      ROLLWAY_BINARYEN: join(tree, "binaryen"),
    },
    stdout: "pipe",
    stderr: "pipe",
  });
  const named = (bytes) => bytes.toString().replaceAll(tree, "<tree>");
  const log = join(tree, "cargo.log");
  return {
    exit: ran.exitCode,
    stdout: named(ran.stdout),
    stderr: named(ran.stderr),
    cargo: existsSync(log) ? named(readFileSync(log)) : "",
  };
}

describe("build-wasm.sh runs its tools at the tree's pins", () => {
  const cases = {
    "each tool at its pin": {},
    "bun at another release": { bun: "1.4.1" },
    "wasm-bindgen at another release": { bindgen: "0.2.126" },
    "wasm-opt at another release": { wasmOpt: "131" },
    "a .prototools that lists no bun": { prototools: 'rust = "1.99.1"\n' },
  };

  for (const [name, given] of Object.entries(cases)) {
    test(name, () => {
      const {
        bun = "1.4.2",
        bindgen = "0.2.127",
        wasmOpt = "132",
        prototools = 'rust = "1.99.1"\nbun = "1.4.2"\n',
      } = given;
      const tree = scratch({
        ".prototools": prototools,
        "Cargo.lock": '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.127"\n',
        "crates/rules/wasm-opt/bun.lock":
          '{\n  "packages": {\n    "binaryen": ["binaryen@132.0.0", "", {}, "sha512-AA=="],\n  }\n}\n',
        "stand-ins/bun": `#!/bin/sh
case $1 in
--version) echo "${bun}" ;;
--bun) shift && exec sh "$@" ;;
*) exit 9 ;;
esac
`,
        "stand-ins/wasm-bindgen": `#!/bin/sh\necho "wasm-bindgen ${bindgen}"\n`,
        "stand-ins/cargo": '#!/bin/sh\necho "cargo $*" >>cargo.log\nexit 1\n',
        "binaryen/bin/wasm-opt": `#!/bin/sh\necho "wasm-opt version ${wasmOpt} (version_${wasmOpt})"\n`,
      });
      const script = "crates/rules/build-wasm.sh";
      copyFileSync(join(scripts, "build-wasm.sh"), join(tree, script));
      expect(run(tree, script, ["rollway-rules", "module"])).toMatchSnapshot();
    });
  }
});
