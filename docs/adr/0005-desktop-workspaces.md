# Isolate desktop dependency graphs

Each desktop executable has a Cargo workspace and lockfile under
`clients/desktop-*`. All six depend on the same desktop and game code by
path. The root workspace keeps the convenient `bellwake --ui` launcher,
which can link several panel libraries into one executable.

Use the standalone builds for dependency, size and performance comparisons.
They expose the cost of shipping one adapter. A combined build can unify
features across adapters and its binary size includes multiple frameworks.

The comparison harness checks for changes to the renderer, build settings
and replay output. Controlled comparisons reject renderer or profile drift.
Independent comparisons report that drift and allow testing different
configurations. Both require the same workload. The tradeoff is maintaining
and auditing seven lockfiles whenever a common dependency changes.
