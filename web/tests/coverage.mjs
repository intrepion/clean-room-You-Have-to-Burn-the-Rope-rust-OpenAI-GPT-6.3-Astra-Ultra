import { build } from "astro";
import istanbul from "istanbul-lib-coverage";
import { createInstrumenter } from "istanbul-lib-instrument";
import { globSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { resolve } from "node:path";
import { run } from "node:test";
import { spec } from "node:test/reporters";
import { fileURLToPath } from "node:url";
import { finished } from "node:stream/promises";

// Instrument the original TypeScript once, before bundling or stripping types.
// Seed all modules with zeroes so that unused files count against coverage.
const map = istanbul.createCoverageMap({});
const modules = new Map();
for (const file of globSync("src/**/*.ts", { exclude: ["**/*.d.ts"] })) {
  const instrument = createInstrumenter({
    esModules: true,
    parserPlugins: ["typescript"],
  });
  const code = instrument.instrumentSync(
    readFileSync(file, "utf8"),
    file.replaceAll("\\", "/"),
  );
  map.addFileCoverage(instrument.lastFileCoverage());
  modules.set(resolve(file), code);
}

// Keep the normal build, including the GitHub Pages artifact, clean.
const outDir = "./.coverage";
process.env.BELLWAKE_COVERAGE = outDir;
await build({
  outDir,
  cacheDir: "./.astro/coverage",
  vite: {
    define: {
      "import.meta.env.PUBLIC_BELLWAKE_SERVER": "globalThis.testServer",
    },
    plugins: [
      {
        name: "bellwake-coverage",
        enforce: "pre",
        transform(_source, id) {
          return modules.get(resolve(id));
        },
      },
    ],
  },
});

// Node runs the offline discovery tests against the same instrumented source.
registerHooks({
  load(url, context, next) {
    const code = url.startsWith("file:") && modules.get(fileURLToPath(url));
    return code
      ? { format: "module-typescript", source: code, shortCircuit: true }
      : next(url, context);
  },
});
const tests = run({
  isolation: "none",
  files: ["tests/discovery.test.mjs", "tests/browser.test.mjs"],
});
tests.on("test:fail", () => {
  process.exitCode = 1;
});
const reporter = tests.compose(spec);
reporter.pipe(process.stdout);
await finished(reporter);
if (process.exitCode) process.exit(process.exitCode);

map.merge(globalThis.__coverage__);
const { browserCoverage } = await import("./browser.test.mjs");
if (!browserCoverage.length) throw Error("No browser coverage was captured");
for (const data of browserCoverage) map.merge(data);

const summary = {};
for (const file of map.files().sort()) {
  const coverage = map.fileCoverageFor(file);
  const { lines, branches } = coverage.toSummary();
  summary[file.replace(/^src\//, "web/")] = {
    lines: [lines.covered, lines.total],
    branches: [branches.covered, branches.total],
  };
  console.log(
    file,
    `lines ${lines.covered}/${lines.total}, branches ${branches.covered}/${branches.total}`,
  );
  if (lines.covered < lines.total)
    console.log("Missed lines", coverage.getUncoveredLines());
  if (branches.covered < branches.total) {
    const missed = Object.keys(coverage.b)
      .filter((key) => coverage.b[key].includes(0))
      .map((key) => coverage.branchMap[key].line);
    console.log("Incomplete branches on lines", [...new Set(missed)]);
  }
}
mkdirSync("../target/quality/web", { recursive: true });
writeFileSync(
  "../target/quality/web.json",
  JSON.stringify(summary, null, 2) + "\n",
);
writeFileSync("../target/quality/web/istanbul.json", JSON.stringify(map));
