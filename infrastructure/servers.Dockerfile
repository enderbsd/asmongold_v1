# syntax=docker/dockerfile:1
# The servers' image: their binaries, built by make with --config=release and staged as the build context
# (Makefile.servers, servers-image), on the libraries they need.

# Strip setuid/setgid bits: NixOS dockerd's RestrictSUIDSGID refuses to extract them.
FROM debian:trixie-slim AS runtime-libs
RUN find / -xdev \( -perm -4000 -o -perm -2000 \) -exec chmod a-s {} +

FROM scratch
COPY --from=runtime-libs / /
COPY . /app/
RUN missing=$(find /app -type f -perm -u+x -exec ldd {} + 2>&1 | grep 'not found' || true); \
    [ -z "$missing" ] || { echo "runtime lacks libraries:"; echo "$missing"; exit 1; }
WORKDIR /app
USER 1000:1000
