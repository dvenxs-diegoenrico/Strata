#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
../../node_modules/.bin/esbuild engine.ts --bundle --format=iife --global-name=StrataEngine --target=es2020 --minify --outfile=${1:-engine.bundle.js} --loader:.json=json
