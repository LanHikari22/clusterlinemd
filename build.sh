#!/bin/sh

script_dir=$(dirname "$(readlink -f "$0")")

# Build the rust part
cd $script_dir/hello-wasm/
wasm-pack build --target web && wpe --silent --output-folder ./pkg && \

cd $script_dir/ && \
npm install && npm run build
