# docker build -f deploy/Dockerfile --target game_server -t kampilan-server .
FROM rust:1.97-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p master -p game_server

FROM debian:bookworm-slim AS game_server
COPY --from=build /src/target/release/game_server /usr/local/bin/
USER 1000
EXPOSE 27100/udp
ENTRYPOINT ["game_server"]

FROM debian:bookworm-slim AS master
COPY --from=build /src/target/release/master /usr/local/bin/
USER 1000
EXPOSE 8080
ENTRYPOINT ["master"]
