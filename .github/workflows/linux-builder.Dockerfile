FROM scratch
ADD ubuntu-base-24.04.5-base-amd64.tar.gz /
COPY ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

# Preserve the already-reviewed Noble startup/runtime inputs. APT verifies
# the archive signatures; the index pins also reject a changed snapshot.
RUN rm -f /etc/apt/sources.list.d/*.sources /etc/apt/sources.list.d/*.list \
    && printf '%s\n' \
      'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261015T000000Z/ noble main' \
      'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261015T000000Z/ noble-updates main' \
      > /etc/apt/sources.list \
    && apt-get -o Acquire::Languages=none -o APT::Update::Error-Mode=any update \
    && (cd /var/lib/apt/lists && printf '%s\n' \
      'cdb2f31d809f589719a53c6ad15f255b27569c4059542ada282aaa21b8e164b0  snapshot.ubuntu.com_ubuntu_20261015T000000Z_dists_noble_InRelease' \
      '44ee060d339e5a3840a385273ca174eda716f44f11eb5d7e7c40e7aa72b5c074  snapshot.ubuntu.com_ubuntu_20261015T000000Z_dists_noble-updates_InRelease' \
      | sha256sum --check) \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      gcc python3 git \
      base-files=13ubuntu10.5 \
      gcc-13-base=13.3.0-6ubuntu2~24.04.1 \
      gcc-14-base=14.2.0-4ubuntu2~24.04.1 \
      libgcc-13-dev=13.3.0-6ubuntu2~24.04.1 \
      libgcc-s1=14.2.0-4ubuntu2~24.04.1 \
      libc6=2.39-0ubuntu8.9 libc6-dev=2.39-0ubuntu8.9 \
    && rm -rf /var/lib/apt/lists/*

ENV PATH=/opt/rustup/toolchain/bin:/usr/sbin:/usr/bin:/sbin:/bin
