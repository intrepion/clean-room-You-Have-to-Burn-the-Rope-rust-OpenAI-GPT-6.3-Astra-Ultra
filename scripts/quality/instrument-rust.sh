#!/bin/sh
case "$CARGO_PKG_NAME" in
  bellwake-*) exec "$@" -C instrument-coverage -Zcoverage-options=branch ;;
  *) exec "$@" ;;
esac
