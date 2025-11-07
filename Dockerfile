FROM rust

WORKDIR /home

# Copy all files from the current directory to the container
COPY ./ .

# Print the current directory and its contents
RUN pwd && ls -la

# Download required files and save them in ./servingfiles
RUN apt-get update && apt-get install -y curl && \
    mkdir -p ./servingfiles && \
    curl -o ./servingfiles/condensedtitleinfo.bincode https://storage.googleapis.com/majorization_serving_files_y7nrc4srj2zw7ifeanducjdaxywiancun/servingfiles/condensedtitleinfo.bincode && \
    curl -o ./servingfiles/onnxtest.onnx https://storage.googleapis.com/majorization_serving_files_y7nrc4srj2zw7ifeanducjdaxywiancun/servingfiles/onnxtest.onnx && \
    curl -o ./servingfiles/titleembeddingsexport.json https://storage.googleapis.com/majorization_serving_files_y7nrc4srj2zw7ifeanducjdaxywiancun/servingfiles/titleembeddingsexport.json && \
    rm -rf /var/lib/apt/lists/*

# Print the current directory and its contents
RUN pwd && ls -la

# Install the Rust server
RUN cargo install --path server

# Set the default command to run the server
CMD ["server"]