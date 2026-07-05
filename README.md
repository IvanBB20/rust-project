# Image Lab

A small Rust web app for experimenting with image processing: Sobel edge
detection, histogram equalization, flood fill, and a handful of filters
(grayscale, invert, brightness, blur, sepia).

There's no login. Upload an image, run an operation, and see the result in
the browser. Every run is saved to disk (`data/uploads`, `data/processed`,
`data/history.json`), so the history gallery survives server restarts.

## Running

```sh
cargo run
```

Then open http://127.0.0.1:8080.

## Layout

- `src/imaging/` - the image algorithms, each operating on in-memory images
  with no I/O of their own (`edge_detect.rs`, `histogram.rs`,
  `flood_fill.rs`, `filters.rs`), dispatched via the `Operation` enum in
  `mod.rs`.
- `src/history.rs` - disk-backed run history (JSON file, no database).
- `src/server.rs` - the Axum HTTP API (`POST /api/process`,
  `GET /api/history`) and static file serving.
- `web/` - the frontend (plain HTML/CSS/JS, no build step).
- `assets/samples/` - sample images to try the app with.
