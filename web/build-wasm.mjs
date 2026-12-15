import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";

const cwd = new URL("../", import.meta.url);
const target = "wasm32-unknown-unknown";
const output = execFileSync(
  "cargo",
  [
    "build",
    "--locked",
    "-p",
    "bellwake-web",
    "--target",
    target,
    "--profile",
    "wasm",
    "--message-format=json-render-diagnostics",
  ],
  { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] },
);
const artifact = output
  .trim()
  .split("\n")
  .flatMap((line) => JSON.parse(line).filenames ?? [])
  .find((name) => name.endsWith(".wasm"));
if (!artifact) throw new Error("Cargo produced no WebAssembly module");
copyFileSync(artifact, new URL("./public/bellwake.wasm", import.meta.url));
for (const font of ["pixelify-sans", "space-grotesk"]) {
  copyFileSync(
    new URL("./node_modules/@fontsource/" + font + "/LICENSE", import.meta.url),
    new URL("./public/" + font + "-LICENSE.txt", import.meta.url),
  );
}
