FROM rust:latest
RUN curl --proto '=https' --tlsv1.2 -LsSf https://github.com/astral-sh/uv/releases/download/0.9.13/uv-installer.sh | sh
RUN cargo install just
COPY . /librosa
CMD /bin/bash