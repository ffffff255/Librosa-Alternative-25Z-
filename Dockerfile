FROM python:3.12-slim

ENV PATH="/root/.local/bin:/root/.cargo/bin:${PATH}"

RUN apt-get update && apt-get install -y \
    curl build-essential git pkg-config libssl-dev cmake \
    && rm -rf /var/lib/apt/lists/*

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y --default-toolchain 1.92.0

RUN curl --proto '=https' --tlsv1.2 -sSf https://just.systems/install.sh | bash -s -- --to /usr/bin
RUN curl -LsSf https://astral.sh/uv/install.sh | sh

COPY ./zpr-25z-librosa-alternative /librosa
WORKDIR /librosa
RUN just build-whole
RUN just test-all

COPY ./lib-test /bench
RUN cp dist/librosa_alternative-0.1.0-py3-none-any.whl /bench

WORKDIR /bench
RUN uv sync
ENV PATH="/bench/.venv/bin:$PATH"
RUN pip install --upgrade pip
RUN uv pip install ./librosa_alternative-0.1.0-py3-none-any.whl

RUN python3 --version

CMD ["/bin/bash"]
