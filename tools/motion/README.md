# prybar-motion

A small program that turns a text prompt into a motion file (BVH). `prybar
animate generate` and the MCP tool `generate_motion` run it. It is separate
because prybar itself contains no C code.

It is built from `main.c` and the
[SprongMotion runtime](https://github.com/SegerEnd/sprongmotion-runtime)
(C11, no dependencies), tried with commit `e11fe9a`, version 1.1.0:

```sh
git clone https://github.com/SegerEnd/sprongmotion-runtime
git -C sprongmotion-runtime checkout e11fe9a
make SPRONG=sprongmotion-runtime
make install SPRONG=sprongmotion-runtime BIN=<folder of prybar>
```

Windows: the same with MinGW-w64. Only built and run on macOS (arm64) so far.

    prybar-motion <model.gguf> <prompt.txt> <out.bvh> <seconds> <seed> [<path.txt>]

prints one line of JSON (`model`, `runtime`, `frames`, `fps`,
`unknown_words`); a failure goes to stderr with exit code 1.

## Licences

Runtime and model: Copyright 2026 Seger Endendijk
([segerend.nl](https://segerend.nl)), Apache License 2.0. `model/` has the
LICENSE and NOTICE of the model; `prybar animate setup` puts them beside the
downloaded file. Whoever passes on the built program or the model passes them
on too, with the NOTICE of the runtime. The demo video, the thumbnail and the
monkey character of SprongMotion are not licensed and not used here.
