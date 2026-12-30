#!/bin/bash
# väntar tills jobbets kvitto finns, eller tills tiden gått ut (sekunder)
slut=$((SECONDS+$2)); until [ -f "/home/ran/src/rust/cathedralbevy/logs/capped_verification/claimed/$1/result.json" ] || (( SECONDS > slut )); do sleep 10; done
[ -f "/home/ran/src/rust/cathedralbevy/logs/capped_verification/claimed/$1/result.json" ] && echo "KLART $1 $(grep -o '"exit_code": [0-9-]*' "/home/ran/src/rust/cathedralbevy/logs/capped_verification/claimed/$1/result.json")" || echo "INTE KLART $1"
