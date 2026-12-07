FROM scratch
ADD ubuntu-base-24.04.5-base-amd64.tar.gz /
COPY ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY linux-builder-packages.sh /linux-builder-packages.sh

# Select the reviewed Noble startup/runtime inputs. APT verifies
# the archive signatures; the index pins also reject a changed snapshot.
RUN rm -f /etc/apt/sources.list.d/*.sources /etc/apt/sources.list.d/*.list \
    && printf '%s\n' \
      'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/ noble main' \
      'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/ noble-updates main' \
      'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://snapshot.ubuntu.com/ubuntu/20261207T090000Z/ noble-security main' \
      > /etc/apt/sources.list \
    && apt-get -o Acquire::Languages=none -o APT::Update::Error-Mode=any update \
    && (cd /var/lib/apt/lists && printf '%s\n' \
      'cdb2f31d809f589719a53c6ad15f255b27569c4059542ada282aaa21b8e164b0  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble_InRelease' \
      'a94e09a801574bccf1b47d4c07ac87ef38ca2837665d8476e093370a73ec0e94  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble-updates_InRelease' \
      'acca6fccffd80c2be2d0b8b121e1f8cc46db99851210132d765d4c791a394ee4  snapshot.ubuntu.com_ubuntu_20261207T090000Z_dists_noble-security_InRelease' \
      | sha256sum --check) \
    && install -d -o _apt -g root -m 0700 /var/cache/apt/archives/partial \
    && (cd /var/cache/apt/archives && sh /linux-builder-packages.sh download)

RUN --network=none sh /linux-builder-packages.sh install \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

ENV PATH=/opt/rustup/toolchain/bin:/usr/sbin:/usr/bin:/sbin:/bin
