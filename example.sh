#!/bin/bash

set -u

wsm="./primitive2splitmix64.wasm"

run_wasi() {
  input=$( echo $1 | tr -d "-" )
	mode=$2

	wasmtime \
		run \
		--env ENV_INTEGER="${input}" \
		--env ENV_MODE="${mode}" \
		"${wsm}"
}

echo 0 values
run_wasi 0 octet
run_wasi 0 word
run_wasi 0 dword
run_wasi 0 qword
run_wasi 0 dqword
echo

echo 1234567 values
run_wasi 1234567 octet
run_wasi 1234567 word
run_wasi 1234567 dword
run_wasi 1234567 qword
run_wasi 1234567 dqword
echo

echo 0123456789abcdef values
run_wasi 0x0123456789abcdef octet
run_wasi 0x0123456789abcdef word
run_wasi 0x0123456789abcdef dword
run_wasi 0x0123456789abcdef qword
run_wasi 0x0123456789abcdef dqword
echo

echo cafef00d-0123-beef-face-864299792458 values
run_wasi 0xcafef00d-0123-beef-face-864299792458 octet
run_wasi 0xcafef00d-0123-beef-face-864299792458 word
run_wasi 0xcafef00d-0123-beef-face-864299792458 dword
run_wasi 0xcafef00d-0123-beef-face-864299792458 qword
run_wasi 0xcafef00d-0123-beef-face-864299792458 dqword
echo
