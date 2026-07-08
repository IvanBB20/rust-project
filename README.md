# Image Lab

A small Rust web app for experimenting with image processing: Sobel edge
detection, histogram equalization, flood fill, and a wide set of filters,
adjustments, and effects (grayscale, invert, sepia, blur, sharpen,
brightness, contrast, saturation, hue rotation, pixelate, vignette, emboss,
threshold, posterize, rotate, flip).

There's no login. Upload an image (or drag & drop, paste from the
clipboard, or pick a bundled sample), tune the parameters with live
CSS-approximated previews, run the operation, and inspect the result with a
draggable before/after comparison slider. Results can be downloaded or fed
back in as the next input to stack operations. Every run is saved to disk
(`data/uploads`, `data/processed`, `data/history.json`), so the history
gallery survives server restarts; runs can be deleted individually or
cleared entirely from the UI.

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
- `src/server.rs` - the Axum HTTP API and static file serving:
  - `POST /api/process` - run an operation on an uploaded image
  - `GET /api/history` - list past runs
  - `DELETE /api/history/:id` - delete one run (and its files)
  - `DELETE /api/history` - clear all runs
  - `GET /api/samples` - list bundled sample images
- `web/` - the frontend (plain HTML/CSS/JS, no build step).
- `assets/samples/` - sample images, served at `/samples/` and offered as
  one-click inputs in the UI.
