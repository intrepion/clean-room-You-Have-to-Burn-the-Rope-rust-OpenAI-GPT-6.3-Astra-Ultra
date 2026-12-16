#!/usr/bin/env bash
# Run real mutations in disposable copies. Never modify the working checkout.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/quality/mutation
mkdir -p "$out"

# Exact sites only. See docs/quality.md before changing these exceptions.
# LEFT/RIGHT and RIGHT/JUMP are disjoint bits, so OR and XOR are equivalent.
# The direction comparison runs only for nonzero input.
# Adding to the remainder instead of subtracting makes the tick loop infinite.
cargo mutants -C=--locked -p bellwake-game -f crates/game/src/lib.rs \
    -E '^crates/game/src/lib\.rs:79:59: replace \| with \^ in Game::frame$' \
    -E '^crates/game/src/lib\.rs:187:37: replace \| with \^ in replay_input$' \
    -E '^crates/game/src/lib\.rs:148:49: replace < with <= in Run::step$' \
    -E '^crates/game/src/lib\.rs:123:32: replace -= with \+= in Game::advance$' \
    -j "${MUTATION_JOBS:-2}" --timeout 30 --output "$out"
# An empty selection or an unbuildable mutant isn't evidence that tests caught a bug.
test -s "$out/mutants.out/caught.txt"
test ! -s "$out/mutants.out/unviable.txt"
