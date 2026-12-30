# From the folder above: docker build -f service/Dockerfile -t excalipanel-server .
FROM rust:1.100-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p excalipanel-service

# the app for browsers. Whoever doesn't want it leaves out this stage, and the two lines with "editor" below
FROM rust:1.100-bookworm AS editor
RUN rustup target add wasm32-unknown-unknown && apt-get update && apt-get install -y --no-install-recommends brotli
WORKDIR /src
COPY . .
RUN service/editor/build.sh /editor

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata fonts-dejavu-core && rm -rf /var/lib/apt/lists/* && useradd --system --create-home --home-dir /data excalipanel
COPY --from=build /src/target/release/excalipanel-server /src/target/release/excalipanel-sync /usr/local/bin/
COPY --from=editor /editor /usr/share/excalipanel/editor
USER excalipanel
ENV EXCALIPANEL_DATA=/data EXCALIPANEL_LISTEN=0.0.0.0:8080
ENV EXCALIPANEL_EDITOR=/usr/share/excalipanel/editor
VOLUME /data
EXPOSE 8080
CMD ["excalipanel-server"]
