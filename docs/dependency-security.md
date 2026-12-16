# Dependency security

## Set up a clone

Use the project's stable Rust toolchain, Node 26, npm and a POSIX shell
(Git Bash on Windows). From the repository root, install the scanners,
then run the same check that runs on GitHub.

```sh
cargo install --locked --version 0.23.0 cargo-audit
cargo install --locked --version 0.22.3 cargo-deny
./scripts/check-dependencies.sh
```

Enable the tracked hook once per clone. Check for an existing hooks directory
first. If you already use a hook manager, have it call `.githooks/pre-push`
with Git's arguments and standard input instead of replacing your configuration.

```sh
git config --get core.hooksPath
git config --local core.hooksPath .githooks
```

[The hook](../.githooks/pre-push) scans a temporary snapshot of each distinct
commit at the tip of a pushed ref. It skips deletions and leaves unstaged
changes out of the scan. It needs network access for current advisory data.
A missing tool or a failed scan stops the push.

## What blocks a change

The [shared script](../scripts/check-dependencies.sh) runs these checks.

- npm audits the web lockfile, including development dependencies, and fails
  on moderate or higher severity.
- Cargo Audit checks the root lockfile and each independent
  `clients/desktop-*/Cargo.lock` for vulnerabilities, unsoundness and yanked
  releases. Unmaintained crates are reported as warnings.
- Cargo Deny checks advisories and sources with all features enabled in each
  workspace. Each desktop client needs its own manifest and committed lockfile.
  Review new sources in [deny.toml](../deny.toml) before adding dependencies
  from Git or a registry other than crates.io.

The [security workflow](../.github/workflows/security.yml) runs on pushes,
pull requests, merge groups, manual dispatch and daily at 08:23 UTC.
It also checks the npm manifest against the lockfile. On pull requests,
GitHub Dependency Review checks newly introduced dependencies in the
dependency graph at moderate severity or above.

The required GitHub Actions check on `main` is **Dependency audit**. Push a
topic branch, let the check run and merge through a pull request. Update
the branch if it falls behind `main`. A new commit pushed straight to
`main` has no prior passing check. Keep the job name in sync with branch
protection if you change it.

## Dependabot and platform coverage

GitHub's Dependabot alerts and automatic security updates are repository
settings. [dependabot.yml](../.github/dependabot.yml) configures Cargo, npm,
Gradle, SwiftPM and GitHub Actions. A zero version PR limit keeps ordinary
package upgrades separate from [security updates](https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference#open-pull-requests-limit).

- Trusted builds on `main` submit the resolved Android graph to GitHub.
  Only that job gets write permission. Some [transitive Gradle findings](https://docs.github.com/en/code-security/reference/supply-chain-security/supported-ecosystems-and-repositories#gradle)
  need a manual parent upgrade.
- The iOS app currently links the local Rust XCFramework. There are no
  Swift packages to scan. When adding SwiftPM dependencies, commit the
  manifest and resolved versions under `ios/` and verify that the packages
  appear in the dependency graph.
- Actions are pinned by commit. GitHub [does not issue alerts for SHA pins](https://docs.github.com/en/code-security/reference/supply-chain-security/dependency-graph-supported-package-ecosystems).
  Dependabot checks weekly for updates and groups them into one version PR.

For a finding, trace the parent with `npm explain PACKAGE` in `web/` or
`cargo tree --locked --all-features -i CRATE` in the affected workspace.
For a shared dependency, check each affected lockfile. Update the dependency
and lockfiles, then rerun the scan and the affected tests. If an upstream version
range blocks a fix, test any temporary override against each consumer and
remove it once upstream accepts a patched release.
