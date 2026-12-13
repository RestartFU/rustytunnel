#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --example parity
root="$PWD"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
(cd parity && go build -mod=readonly -o "$work/oracle" .)
"$work/oracle" > "$work/packets.txt"
cmp parity/packets.txt "$work/packets.txt"
cargo test --locked --test corpus
cp parity/go.mod parity/go.sum parity/testdata/interop.go "$work/"
(cd "$work" && go build -mod=mod -o peer interop.go)
GOPHERTUNNEL_PEER="$work/peer" cargo test --locked --test interop -- --ignored
awk '!seen[$5]++ {printf "{\"name\":\"%s\",\"args\":[\"%s\"]}\n",$2 "-" NR,$5}' parity/packets.txt > "$work/inputs.jsonl"
cd "$work"
rust-anything app record . --inputs inputs.jsonl --no-traps -- ./oracle
rust-anything app replay . --build "$root/target/debug/examples/parity"
