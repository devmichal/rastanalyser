# Run app:

```bash
cargo run --bin server
```

## debug

```bash
ss -tlnp | grep 50051
```

```bash
 sudo tshark -i enp0s3 -f "port 50051" -Y http2 -V
```