#!/bin/sh
set -eu
export LC_ALL=C
snapshot=https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/

mode=$1
shift
if [ "$mode" = fetch ]; then
    pool=$1 filename=$2 size=$3 hash=$4
    part=partial/$filename
    trap 'rm -f -- "$part" "$part.FAILED"' EXIT
    PATH=$PATH:/usr/lib/apt
    # Only the pinned indexes select versions. The other endpoints serve payloads, not metadata.
    for round in 1 2; do
        for base in "$snapshot" https://archive.ubuntu.com/ubuntu/ \
            https://security.ubuntu.com/ubuntu/ \
            https://snapshot.ubuntu.com/ubuntu/20261207T000000Z/ \
            https://snapshot.ubuntu.com/ubuntu/20261206T000000Z/
        do
            rm -f -- "$part" "$part.FAILED"
            if timeout -k 2 20 apt-helper -o Acquire::Retries=0 -o Acquire::https::Timeout=10 \
                -o Acquire::https::AllowRedirect=false download-file "$base$pool" "$part" "$hash" \
                && [ "$(stat -c %s -- "$part")" -eq "$size" ]
            then
                mv -T -- "$part" "$filename"
                exit 0
            fi
        done
    done
    printf 'Unable to acquire verified Ubuntu package %s\n' "$filename" >&2
    exit 1
fi

# Update the base packages in the same reviewed transaction as the build tools.
set -- install -y --no-install-recommends \
    gcc=4:13.2.0-7ubuntu1 python3=3.12.3-0ubuntu2.1 git=1:2.43.0-1ubuntu7.5 \
    base-files=13ubuntu10.5 \
    gcc-13-base=13.3.0-6ubuntu2~24.04.1 \
    gcc-14-base=14.2.0-4ubuntu2~24.04.1 \
    libgcc-13-dev=13.3.0-6ubuntu2~24.04.1 \
    libgcc-s1=14.2.0-4ubuntu2~24.04.1 \
    libc6=2.39-0ubuntu8.12 libc6-dev=2.39-0ubuntu8.12 libc-bin=2.39-0ubuntu8.12 \
    apt=2.8.4ubuntu0.1 libapt-pkg6.0t64=2.8.4ubuntu0.1 \
    bsdutils=1:2.39.3-9ubuntu6.7 util-linux=2.39.3-9ubuntu6.7 mount=2.39.3-9ubuntu6.7 \
    libblkid1=2.39.3-9ubuntu6.7 libmount1=2.39.3-9ubuntu6.7 \
    libsmartcols1=2.39.3-9ubuntu6.7 libuuid1=2.39.3-9ubuntu6.7 \
    libaudit-common=1:3.1.2-2.1ubuntu0.1 libaudit1=1:3.1.2-2.1ubuntu0.1 \
    liblzma5=5.6.1+really5.4.5-1ubuntu0.4 libpcre2-8-0=10.42-4ubuntu2.2 \
    libssl3t64=3.0.13-0ubuntu3.18 libsystemd0=255.4-1ubuntu8.19 libudev1=255.4-1ubuntu8.19 \
    perl-base=5.38.2-3.2ubuntu0.7 zlib1g=1:1.3.dfsg-3.1ubuntu2.3
case "$mode" in
    install) DEBIAN_FRONTEND=noninteractive exec apt-get --no-download "$@" ;;
    download) plan=$(apt-get -o Acquire::ForceHash=SHA256 --print-uris "$@") ;;
    *) exit 2 ;;
esac

# APT's cache basename is not the pool basename (for example it includes encoded epochs).
rows=$(printf '%s\n' "$plan" | awk -v prefix="'$snapshot" -v quote="'" '
    substr($0, 1, 1) == quote {
        pool = substr($1, length(prefix) + 1, length($1) - length(prefix) - 1)
        path = pool
        gsub(/%2[bB]|%7[eE]/, "+", path)
        if (NF != 4 || index($1, prefix) != 1 || substr($1, length($1)) != quote ||
            path !~ /^pool\/main\/[a-z0-9]+\/[a-z0-9][a-z0-9.+-]*\/[a-zA-Z0-9+._~-]+\.deb$/ ||
            $2 !~ /^[a-z0-9][a-zA-Z0-9._+~%-]*\.deb$/ || seen[$2]++ ||
            $3 !~ /^[1-9][0-9]*$/ || $4 !~ /^SHA256:[a-f0-9]+$/ || length($4) != 71)
            exit 1
        print pool, $2, $3, $4
        count++
    }
    END { if (!count) exit 1 }
') || { printf 'Invalid or empty pinned APT download plan\n' >&2; exit 1; }
printf '%s\n' "$rows" | xargs -P 8 -n 4 sh "$0" fetch
