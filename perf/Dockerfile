# The frame-path A/B benchmark and its dashboard. Build context: the repository root.
#   docker build -f perf/Dockerfile .
FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake nasm pkg-config && rm -rf /var/lib/apt/lists/*
# libjpeg-turbo 3.x: the `turbojpeg` crate needs its API, which Debian does not ship yet.
RUN git clone --depth 1 --branch 3.1.2 https://github.com/libjpeg-turbo/libjpeg-turbo /ljt \
 && cmake -S /ljt -B /ljt/b -DCMAKE_INSTALL_PREFIX=/usr/local -DCMAKE_BUILD_TYPE=Release \
 && make -C /ljt/b -j"$(nproc)" install && ldconfig
WORKDIR /src
COPY . .
RUN cargo build --release --manifest-path perf/Cargo.toml

FROM debian:bookworm-slim
COPY --from=build /usr/local/lib/ /usr/local/lib/
COPY --from=build /src/perf/target/release/tuigui-perf /usr/local/bin/tuigui-perf
RUN ldconfig
ENV ROUNDS=8
EXPOSE 8080
CMD ["tuigui-perf", "serve"]
