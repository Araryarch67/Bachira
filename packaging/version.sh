#!/bin/bash
# prints the version, which stands in Cargo.toml and nowhere else
v=$(sed -n '/^\[workspace.package\]/,/^\[profile/s/^version = "\(.*\)"$/\1/p' "$(dirname "$(readlink -f "$0")")/../Cargo.toml")
[[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Not a version: $v" >&2; exit 1; }
echo "$v"
