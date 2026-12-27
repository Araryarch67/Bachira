#!/bin/bash
# prints the version, which stands in bachira/__init__.py and nowhere else
v=$(sed -n 's/^VERSION = "\(.*\)"$/\1/p' "$(dirname "$(readlink -f "$0")")/../bachira/__init__.py")
[[ $v =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Not a version: $v" >&2; exit 1; }
echo "$v"
