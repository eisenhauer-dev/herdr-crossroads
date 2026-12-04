#!/bin/sh
set -eu
export LC_ALL=C
snapshot=https://snapshot.ubuntu.com/ubuntu/20261015T000000Z/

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
            https://snapshot.ubuntu.com/ubuntu/20261016T000000Z/ \
            https://snapshot.ubuntu.com/ubuntu/20261012T000000Z/ \
            https://snapshot.ubuntu.com/ubuntu/20261014T120000Z/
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

set -- install -y --no-install-recommends gcc python3 git \
    base-files=13ubuntu10.5 \
    gcc-13-base=13.3.0-6ubuntu2~24.04.1 \
    gcc-14-base=14.2.0-4ubuntu2~24.04.1 \
    libgcc-13-dev=13.3.0-6ubuntu2~24.04.1 \
    libgcc-s1=14.2.0-4ubuntu2~24.04.1 \
    libc6=2.39-0ubuntu8.9 libc6-dev=2.39-0ubuntu8.9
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
