#!/usr/bin/env bash
# Dash drops Cargo's hyphenated CARGO_BIN_EXE_bellwake-server before exec.
case "$CARGO_PKG_NAME" in
  bellwake-*) exec "$@" -C instrument-coverage -Zcoverage-options=branch ;;
  *) exec "$@" ;;
esac
