# pngme

A command-line tool to hide messages in PNG files.

This project is based on the [PNGme: An Intermediate Rust Project](https://jrdngr.github.io/pngme_book/introduction.html) book.

## Description

`pngme` allows you to encode, decode, remove, and print messages hidden in the chunks of a PNG file. It's a fun way to learn more about the PNG file format and Rust programming.

## Installation

1.  Clone the repository:
    ```bash
    git clone https://github.com/your-username/pngme.git
    ```
2.  Build the project:
    ```bash
    cd pngme
    cargo build --release
    ```

## Usage

### Encode a message

```bash
./target/release/pngme encode ./path/to/your.png <CHUNK_TYPE> "Your secret message"
```

### Decode a message

```bash
./target/release/pngme decode ./path/to/your.png <CHUNK_TYPE>
```

### Remove a message

```bash
./target/release/pngme remove ./path/to/your.png <CHUNK_TYPE>
```

### Print all messages

```bash
./target/release/pngme print ./path/to/your.png
```

## License

This project is licensed under the MIT License.
