#!/usr/bin/env bash
# Fail if a host from the gitignored .private-hosts made it into the build.
# Also fails when the list is missing, so a fresh clone cannot upload unchecked.
set -uo pipefail
dir="${1:-public}"
list="${2:-.private-hosts}"

hosts=$(grep -vE '^[[:space:]]*(#|$)' "$list" | sed 's/[[:space:]]//g')
if [ -z "$hosts" ]; then
	echo "ERROR: $list is missing or empty, not uploading" >&2
	exit 1
fi

grep -rliF --exclude-dir=_img -e "$hosts" -- "$dir"
case $? in
	0) echo "ERROR: private host in the files above, not uploading (run 'make prepare hugo-generate')" >&2; exit 1 ;;
	1) exit 0 ;;
	*) echo "ERROR: could not check $dir, not uploading" >&2; exit 1 ;;
esac
