#!/bin/sh
cd "$(dirname "$0")"
swift build -c release -j "${JIN_MAX_THREADS:-4}" "$@" 2>&1 | rg "error:|warning:|Build complete|Compiling" | rg -v "^\[" | cut -c1-300 | head -40
