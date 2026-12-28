#!/usr/bin/env bash
# in-container.sh IMAGE COMMAND [FILE...] - runs a command in a Docker container that gets copies of ci/, the tests in C, the
#   packages and these files, and fetches the notes about what has been tested. Exit code 75: the image can't be downloaded.
# VM_MINUTES is the time after which it gives up (60), so the log shows how far a container got that hangs.
set -euo pipefail
[ $# -ge 2 ] || { sed -n '2,4s/^# \{0,1\}//p' "$0"; exit 2; }
cd "$(dirname "$0")/../.."
image=$1 command=$2; shift 2
for try in 1 2 3 4 5; do ! timeout -k 10 300 docker pull -q "$image" || break; [ $try -lt 5 ] || exit 75; sleep $((10 * try)); done
box=$(docker create "$image" sh -c "cd /work && $command") tested=$(mktemp -d)
trap 'docker rm -f "$box" >/dev/null; rm -r "$tested"' EXIT
tar --transform 's,^,work/,' -cf - ci tests/*.c target/packages "$@" | docker cp - "$box:/"
timeout -k 10 "${VM_MINUTES:-60}m" docker start -a "$box"
if docker cp "$box:/work/target/tested" "$tested/" 2>/dev/null; then
	mkdir -p target/tested # There can be notes from others already.
	for notes in "$tested"/tested/*; do cat "$notes" >>"target/tested/$(basename "$notes")"; done
fi
