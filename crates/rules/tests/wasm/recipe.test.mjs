// The two scripts that make the archives of Rollway's WebAssembly modules. The
// recipe, crates/rules/build-wasm.sh, is held to its tools' pins
// (tools-at-their-pinned-versions), and crates/rules/dist-wasm.sh to packing
// the module that passed its test and no other
// (each-file-is-built-once-and-taken-everywhere-by-its-digest).
//
// Each case of the recipe runs a copy of the script in a scratch tree of its
// own, whose pins the case writes, with stand-ins first on PATH for bun,
// wasm-bindgen and cargo, and a stand-in for binaryen's package in
// ROLLWAY_BINARYEN. The stand-in for cargo logs what it is asked and fails, so
// a case shows whether the script reached the build.
// Each case of the packing runs a copy of that script beside a stand-in for the
// module's test, which leaves the files that the case names.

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

describe("dist-wasm.sh packs the module that passed its test", () => {
  const brief = [
    "rollway_brief_bg.wasm",
    "rollway_brief_bg.wasm.d.ts",
    "rollway_brief.js",
    "rollway_brief.d.ts",
  ];
  const cases = {
    // The package.json is one more file of the build, which the archive leaves out.
    "the brief's archive": {
      crate: "rollway-brief",
      folder: "brief",
      built: [...brief, "package.json"],
    },
    "a crate with no module": { crate: "rollway", folder: "rollway", built: [] },
    "a test that fails over an earlier archive": {
      crate: "rollway-rules",
      folder: "rules",
      earlier: true,
      built: undefined,
    },
    "a module with no rollway_rules.js": {
      crate: "rollway-rules",
      folder: "rules",
      earlier: true,
      built: ["rollway_rules_bg.wasm", "rollway_rules_bg.wasm.d.ts", "rollway_rules.d.ts"],
    },
  };

  for (const [name, { crate, folder, earlier, built }] of Object.entries(cases)) {
    test(name, () => {
      const archive = `crates/${folder}/dist/${crate}-wasm.tar.gz`;
      const module = `target/wasm/${crate}`;
      const tree = scratch({
        "stand-ins/cargo": `#!/bin/sh
echo "{\\"target_directory\\":\\"$PWD/target\\",\\"version\\":1}"
`,
        [`crates/${folder}/test-wasm.sh`]: built
          ? `mkdir -p ${module} && cd ${module} && touch ./${built.join(" ./")}\n`
          : "exit 1\n",
        // An earlier build's file, which the archive never takes.
        [`${module}/rollway_rules.js`]: "earlier",
        ...(earlier ? { [archive]: "earlier" } : {}),
      });
      const script = "crates/rules/dist-wasm.sh";
      mkdirSync(dirname(join(tree, script)), { recursive: true });
      copyFileSync(join(scripts, "dist-wasm.sh"), join(tree, script));
      const { cargo: _, ...answer } = run(tree, script, [crate]);
      const packed = existsSync(join(tree, archive))
        ? Bun.spawnSync(["tar", "-tzf", join(tree, archive)])
            .stdout.toString()
            .trim()
            .split("\n")
        : "no archive";
      expect({ ...answer, packed }).toMatchSnapshot();
    });
  }
});
