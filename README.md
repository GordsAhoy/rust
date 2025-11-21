# Rust HTTP Server

Small async HTTP server that listens on 127.0.0.1:5005 and accepts POST /message.

Example:

Send a message with curl:

```bash
curl -X POST http://127.0.0.1:5005/message -d 'Hello from curl'
```

Server will respond with `ok` and log the message to stdout.
# rust
