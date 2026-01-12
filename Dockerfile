FROM rust:1.92.0-trixie
RUN cargo install just uv
COPY . /librosa
WORKDIR "/librosa"
RUN just build-whole
RUN just test-all
CMD ["/bin/bash"]