# Echo Server written in Rust
A TCP echo server using Tokio. It listens on `127.0.0.1:8080` and sends back whatever a client sends.

## Requirements
- Python 3.12
- Rust 1.93.0-nightly

## How to run it:
1. run the Rust program using:
```bash
cargo run
```
2. run the Python program using:
```bash 
python client.py
```
By running the python program 
```text
connected <addr:port>
``` 
will be outputed by the rust program.

If closed by `ctrl+c`, 
```text
disconnected <addr:port>
```
is printed.

If the window of python program is closed, the error will be displayed.