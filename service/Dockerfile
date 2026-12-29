# From the folder above: docker build -f service/Dockerfile -t excalipanel-server .
FROM rust:1.100-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p excalipanel-service

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata fonts-dejavu-core && rm -rf /var/lib/apt/lists/* && useradd --system --create-home --home-dir /data excalipanel
COPY --from=build /src/target/release/excalipanel-server /src/target/release/excalipanel-sync /usr/local/bin/
USER excalipanel
ENV EXCALIPANEL_DATA=/data EXCALIPANEL_LISTEN=0.0.0.0:8080
VOLUME /data
EXPOSE 8080
CMD ["excalipanel-server"]
