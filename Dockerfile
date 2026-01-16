FROM rust:1.92.0-trixie
ENV PATH="/root/.local/bin:${PATH}"
RUN curl --proto '=https' --tlsv1.2 -sSf https://just.systems/install.sh | bash -s -- --to /usr/bin
RUN curl -LsSf https://astral.sh/uv/install.sh | sh
# RUN cargo install uv
COPY . /librosa
WORKDIR "/librosa"
RUN just build-whole
RUN just test-all
CMD ["/bin/bash"]