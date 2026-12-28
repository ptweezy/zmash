#!/bin/sh
# distribution.sh [PACKAGE...] - installs what the tests need in a container of a Linux distribution: compilers for C and C++, CMake,
# pkg-config and zlib, or on Debian and Ubuntu other packages. It isn't meant for your own computer. Exit code 75: they can't be
# downloaded now.
set -eu
[ -f /.dockerenv ] || [ -f /run/.containerenv ] || { echo "This isn't a container, so nothing gets installed." >&2; exit 1; }
id=
[ ! -f /etc/os-release ] || id=$(. /etc/os-release && echo "$ID${VERSION_ID:-}")
case $id in debian[89] | ubuntu14.04 | alpine3.6* | amzn2 | amzn2018.03 | '') cmake=;; *) cmake=cmake;; esac # Theirs is older than 3.10.
limit= # An old BusyBox wants other arguments.
! timeout 5 true 2>/dev/null || limit="timeout 600"
again() { # COMMAND...: a few times, because mirrors aren't always there, and some stop in the middle of a file
	for wait in 5 15 30 60 0; do ! $limit "$@" >/tmp/log 2>&1 || return 0; sleep $wait; done
	tail -30 /tmp/log; ! grep "Unable to locate package" /tmp/log || return 1; return 75
}
if command -v apt-get >/dev/null; then
	case $id in debian[89]) # It isn't supported any more, and has moved.
		sed -i -E 's,https?://(deb|security|httpredir|ftp)\.debian\.org,http://archive.debian.org,; /-updates/d' /etc/apt/sources.list
		echo 'Acquire::Check-Valid-Until "false";' >/etc/apt/apt.conf.d/archive;;
	esac
	again apt-get update
	export DEBIAN_FRONTEND=noninteractive
	[ $# -gt 0 ] || set -- gcc g++ libc6-dev make $cmake pkg-config zlib1g
	again apt-get install -y --no-install-recommends "$@"
elif command -v dnf >/dev/null; then again dnf install -y gcc gcc-c++ make cmake pkgconf-pkg-config zlib gzip tar findutils
elif command -v yum >/dev/null; then
	if grep -q 'release 6' /etc/centos-release 2>/dev/null; then # It isn't supported any more, and has moved.
		sed -i 's,^mirrorlist,#&,; s,^#baseurl=http://mirror.centos.org,baseurl=http://vault.centos.org,' /etc/yum.repos.d/CentOS-Base.repo
	fi
	again yum install -y gcc gcc-c++ make $cmake pkgconfig zlib gzip tar findutils
elif command -v zypper >/dev/null; then again zypper -n install gcc gcc-c++ make cmake pkg-config libz1 gzip tar
elif command -v pacman >/dev/null; then again pacman -Sy --noconfirm --needed gcc make cmake pkgconf zlib
elif command -v apk >/dev/null; then
	case $id in
	alpine*) again apk add -U gcc g++ musl-dev make $cmake pkgconf zlib;;
	chimera*) again apk add -U clang musl-devel libunwind-devel gmake cmake pkgconf zlib-ng-compat libarchive-progs;;
	*) again apk add -U gcc glibc-dev make cmake pkgconf zlib;;
	esac
elif command -v xbps-install >/dev/null; then again xbps-install -Syu xbps; again xbps-install -y gcc make cmake pkg-config zlib tar gzip
elif command -v emerge >/dev/null; then : # Its images have a compiler, pkg-config and zlib, and CMake would take too long to build.
else echo "distribution.sh doesn't know this package manager." >&2; exit 1
fi
