# Builds one image with the API, the monitoring program and create_admin.
# self-host/compose.yml starts it. It needs about 4 GB of memory to build.

FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The queries are checked against the stored data, so no database is needed here.
ENV SQLX_OFFLINE=true
# The caches keep compiled dependencies between builds. They are not part of the
# image, so the programs are copied out of them in the same step.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin api --bin worker --bin create_admin \
    && mkdir /out \
    && cp target/release/api target/release/worker target/release/create_admin /out/

FROM debian:bookworm-slim
# Certificates are needed to reach file storage over HTTPS.
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
# A fixed number, so that the files in the volume keep their owner.
RUN useradd --uid 10001 --no-create-home routedesk \
    && install -d -o routedesk -g routedesk /data/files
COPY --from=build /out/ /usr/local/bin/
USER routedesk
EXPOSE 8080
CMD ["api"]
