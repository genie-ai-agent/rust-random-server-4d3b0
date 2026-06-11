# rust-random-server

Tiny Rust + axum server that returns a random number.

## Run

```
cargo run
```

Then:

```
curl http://localhost:3000/random
curl 'http://localhost:3000/random?min=1&max=100'
```

## Endpoints

- `GET /` — usage hint
- `GET /random` — random `u32` in `[0, u32::MAX]`
- `GET /random?min=&max=` — random `u32` in `[min, max]` inclusive
