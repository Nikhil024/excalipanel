# From the folder above: docker build -f service/Dockerfile -t excalipanel-server .
FROM rust:1.100-bookworm AS build
WORKDIR /src
# for whoever builds behind a proxy with certificates of its own
COPY service/deploy /ca
RUN if [ -s /ca/ca.crt ]; then cp /ca/ca.crt /usr/local/share/ca-certificates/own.crt && update-ca-certificates; fi
COPY . .
ENV CARGO_HTTP_CAINFO=/etc/ssl/certs/ca-certificates.crt
# what was built before is kept, so that it's quick the next time
RUN --mount=type=cache,target=/src/target --mount=type=cache,target=/usr/local/cargo/registry \
    cargo build --release --locked -p excalipanel-service -p excalipanel-cli && mkdir /out && cp target/release/excalipanel-server target/release/excalipanel-sync target/release/excalipanel-cli /out/

# the app for browsers. Whoever doesn't want it leaves out this stage, and the two lines with "editor" below
FROM rust:1.100-bookworm AS editor
WORKDIR /src
COPY service/deploy /ca
RUN if [ -s /ca/ca.crt ]; then cp /ca/ca.crt /usr/local/share/ca-certificates/own.crt && update-ca-certificates; fi
ENV CARGO_HTTP_CAINFO=/etc/ssl/certs/ca-certificates.crt
# it's packed smaller with brotli, and works without
RUN rustup target add wasm32-unknown-unknown && { apt-get update && apt-get install -y --no-install-recommends brotli || true; }
COPY . .
RUN --mount=type=cache,target=/src/target-editor --mount=type=cache,target=/usr/local/cargo/registry CARGO_TARGET_DIR=/src/target-editor service/editor/build.sh /editor

FROM debian:bookworm-slim
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /usr/share/zoneinfo /usr/share/zoneinfo
COPY --from=build /out/ /usr/local/bin/
# for letters that the app's own fonts don't have
COPY --from=build /usr/share/fonts/truetype/dejavu /usr/share/fonts/truetype/dejavu
COPY --from=editor /editor /usr/share/excalipanel/editor
RUN useradd --system --create-home --home-dir /data excalipanel
USER excalipanel
ENV EXCALIPANEL_DATA=/data EXCALIPANEL_LISTEN=0.0.0.0:8080
ENV EXCALIPANEL_EDITOR=/usr/share/excalipanel/editor
VOLUME /data
EXPOSE 8080
CMD ["excalipanel-server"]
