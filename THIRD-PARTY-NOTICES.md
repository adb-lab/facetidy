# 📚 Third-party notices

FaceTidy itself is MIT-licensed. It builds on the work of others — thank you! 🙏

## Language and runtime

| Part | Licence | Where |
|---|---|---|
| Blood (language, standard library, `http` package) | MIT | https://github.com/anomalyco/blood |
| Rust standard library | MIT OR Apache-2.0 | https://www.rust-lang.org |

## Face models (downloaded by `scripts/get-models.ps1`, included in the packed `.exe`)

| Model | Licence | Where |
|---|---|---|
| YuNet face detector (`face_detection_yunet_2023mar.onnx`) | MIT | https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet |
| SFace face recogniser (`face_recognition_sface_2021dec.onnx`) | Apache-2.0 | https://github.com/opencv/opencv_zoo/tree/main/models/face_recognition_sface |

The model files are not stored in this repository.

## Tools that are not bundled

| Tool | Note |
|---|---|
| FFmpeg | Used for videos if you have installed it yourself. It is a separate program with its own licence (LGPL/GPL); FaceTidy only starts it. https://ffmpeg.org |

## HEIC photos and patents

HEIC photos are read by [heifer](https://github.com/HarpeLm/Heifer), a decoder written in Rust. Its licence covers the code only.
HEIC pictures are compressed with HEVC (H.265), which is covered by patents in many countries, and heifer comes with no patent licence.
Whoever hands out a build of FaceTidy should check what that means where they live.

## Rust libraries built into the face engine

Taken from `engine/Cargo.lock`. Each library's full licence text is in its source package on https://crates.io.

| Library | Version | Licence |
|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 |
| ascii | 1.1.0 | Apache-2.0 OR MIT |
| autocfg | 1.5.2 | Apache-2.0 OR MIT |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| byteorder-lite | 0.1.0 | Unlicense OR MIT |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| chunked_transfer | 1.5.0 | MIT OR Apache-2.0 |
| color_quant | 1.1.0 | MIT |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 |
| crunchy | 0.2.4 | MIT |
| either | 1.19.0 | MIT OR Apache-2.0 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| fastrand-contrib | 0.1.0 | Apache-2.0 OR MIT |
| fax | 0.2.7 | MIT |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 |
| gif | 0.14.2 | MIT OR Apache-2.0 |
| half | 2.7.1 | MIT OR Apache-2.0 |
| heifer | 1.13.0 | MIT OR Apache-2.0 |
| heifer-core | 1.2.0 | MIT OR Apache-2.0 |
| heifer-hevc-dec | 1.13.0 | MIT OR Apache-2.0 |
| heifer-isobmff | 1.12.0 | MIT OR Apache-2.0 |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 |
| httpdate | 1.0.4 | MIT OR Apache-2.0 |
| image | 0.25.10 | MIT OR Apache-2.0 |
| image-webp | 0.2.5 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| libc | 0.2.192 | MIT OR Apache-2.0 |
| log | 0.4.35 | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| moxcms | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| num_cpus | 1.17.0 | MIT OR Apache-2.0 |
| png | 0.18.1 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| pxfm | 0.2.4 | BSD-3-Clause OR Apache-2.0 |
| quick-error | 2.0.1 | MIT/Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| rayon | 1.12.0 | MIT OR Apache-2.0 |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 |
| rten | 0.28.0 | MIT OR Apache-2.0 |
| rten-base | 0.28.0 | MIT OR Apache-2.0 |
| rten-gemm | 0.28.0 | MIT OR Apache-2.0 |
| rten-onnx | 0.28.0 | MIT OR Apache-2.0 |
| rten-parallel | 0.28.0 | MIT OR Apache-2.0 |
| rten-shape-inference | 0.28.0 | MIT OR Apache-2.0 |
| rten-simd | 0.28.0 | MIT OR Apache-2.0 |
| rten-tensor | 0.28.0 | MIT OR Apache-2.0 |
| rten-vecmath | 0.28.0 | MIT OR Apache-2.0 |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT |
| rustversion | 1.0.23 | MIT OR Apache-2.0 |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| simd-adler32 | 0.3.10 | MIT |
| smallvec | 1.16.7 | MIT OR Apache-2.0 |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| tiff | 0.11.3 | MIT |
| tiny_http | 0.12.0 | MIT OR Apache-2.0 |
| typeid | 1.0.3 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| wasm-bindgen | 0.2.131 | MIT OR Apache-2.0 |
| wasm-bindgen-macro | 0.2.131 | MIT OR Apache-2.0 |
| wasm-bindgen-macro-support | 0.2.131 | MIT OR Apache-2.0 |
| wasm-bindgen-shared | 0.2.131 | MIT OR Apache-2.0 |
| weezl | 0.1.12 | MIT OR Apache-2.0 |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zlib-rs | 0.6.10 | Zlib |
| zmij | 1.0.23 | MIT |
| zune-core | 0.5.6 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg | 0.5.19 | MIT OR Apache-2.0 OR Zlib |
