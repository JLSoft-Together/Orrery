#!/bin/sh
set -e
cd "$(dirname "$0")/rust"
cargo build --release -j "${JIN_MAX_THREADS:-4}"
rm -rf ../generated
./target/release/uniffi-bindgen generate --library target/release/libs2ffi.a --language swift --out-dir ../generated
mkdir -p ../Sources/s2ffiFFI/include ../Sources/S2FFI
cp ../generated/s2ffiFFI.h ../Sources/s2ffiFFI/include/s2ffiFFI.h
cp ../generated/s2ffi.swift ../Sources/S2FFI/s2ffi.swift
printf 'module s2ffiFFI {\n    header "s2ffiFFI.h"\n    export *\n}\n' > ../Sources/s2ffiFFI/include/module.modulemap
printf '#include "s2ffiFFI.h"\n' > ../Sources/s2ffiFFI/shim.c
