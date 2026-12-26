#!/usr/bin/env bash
# android.sh start API        starts a whole Android system in Google's emulator, on one of GitHub's machines
# android.sh PROGRAM [ARG...] runs a program there, as if it were a program of this computer
#   These environment variables go along: SHARE, ZLIB, JOBS and RUST_TEST_THREADS; and LIBRARY and LD_LIBRARY_PATH with the files.
#
# Both the emulator and the system have the license that GitHub has accepted for all of its machines. If one of them ever asks
# for another one, nobody answers, and this fails.
set -euo pipefail
[ $# -ge 1 ] || { sed -n '2,7s/^# \{0,1\}//p' "$0"; exit 2; }
sdk=${ANDROID_HOME:?Android\'s SDK has to be there}
PATH=$sdk/platform-tools:$sdk/emulator:$PATH log=${RUNNER_TEMP:-/tmp}/android.log

if [ "$1" = start ]; then
	[ -n "${GITHUB_ACTIONS:-}" ] || { echo "android.sh installs something, so this only works on a machine of GitHub" >&2; exit 1; }
	image="system-images;android-$2;default;x86_64"
	tools=$(ls -d "$sdk"/cmdline-tools/*/bin | tail -1)
	for try in 1 2 3; do
		"$tools/sdkmanager" --install platform-tools emulator "$image" </dev/null | grep -v '^\[' || true
		[ ! -x "$sdk/emulator/emulator" ] || [ ! -d "$sdk/system-images/android-$2" ] || break
		[ $try != 3 ] || { echo "android.sh: Android $2 can't be installed" >&2; exit 1; }
		sleep 20
	done
	sudo chmod a+rw /dev/kvm # This machine only lives for this job.
	export ANDROID_AVD_HOME=${RUNNER_TEMP:-/tmp}/avd # Without this, the two tools look in different folders.
	mkdir -p "$ANDROID_AVD_HOME"
	echo no | "$tools/avdmanager" create avd --force --name test --package "$image" # It asks if we want to choose the hardware.
	nohup emulator -avd test -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect -memory 3072 -cores 4 >"$log" 2>&1 &
	exit
fi

timeout 300 adb wait-for-device shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 1; done' ||
	{ tail -n 50 "$log"; echo "android.sh: Android doesn't start" >&2; exit 1; }
to=/data/local/tmp/$$-$(basename "$1")
adb shell mkdir -p "$to"
trap 'adb shell rm -rf "$to"' EXIT
push() { adb push "$1" "$to/" >/dev/null || { echo "android.sh: can't copy $1" >&2; exit 1; }; }
push "$1"
vars=TMPDIR=$to
for v in SHARE ZLIB JOBS RUST_TEST_THREADS; do [ -z "${!v+x}" ] || vars+=" $v=${!v}"; done
if [ -n "${LIBRARY:-}" ]; then push "$LIBRARY"; vars+=" LIBRARY=$to/$(basename "$LIBRARY")"; fi
if [ -n "${LD_LIBRARY_PATH:-}" ]; then push "$LD_LIBRARY_PATH/libzmash.so"; vars+=" LD_LIBRARY_PATH=$to"; fi
adb shell "cd $to && $vars ./$(basename "$1") ${*:2}"
