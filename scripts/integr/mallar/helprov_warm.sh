#!/bin/bash
set -euo pipefail
# Bara arbetsytans egna lådor får byggas. En kall kompilering av ett beroende stoppar jobbet.
test -d "$M2_GUARD"
[[ ! -e "$M2_GUARD/blocked" ]] || exit 97
compiler=$1
shift
[[ ${compiler##*/} == rustc ]] || exit 98
crate= next=0 probe=0 kalla= prov=0
for item in "$@"; do
    if ((next)); then crate=$item; next=0; fi
    case "$item" in
      --print|--print=*|-vV|-V|--version) probe=1;;
      --crate-name) next=1;;
      --crate-name=*) crate=${item#*=};;
      --test) prov=1;;
      *.rs) kalla=$item;;
    esac
done
if [[ $probe == 1 && ( -z $crate || $crate == ___ ) ]]; then
    exec "$compiler" "$@"
fi
case "$kalla" in
    src/*|tests/*|crates/cathedral-sim/*|crates/cathedral-backends/*) [[ $PWD == "$M2_TREE" ]] ;;
    *) printf 'M2_STOP_COLD_OR_UNEXPECTED %s %s\n' "$crate" "$kalla" | tee "$M2_GUARD/blocked" >&2; exit 97;;
esac
printf '%s\t%s\t%s\n' "$crate" "$prov" "$kalla" >> "$M2_GUARD/compiler.tsv"
exec "$compiler" "$@"
