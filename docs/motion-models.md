# Choosing a motion model

prybar can turn a sentence ("waves with the right hand") into an animation for a human body. The motion comes from a model you choose. You need none of them for gun reloads, doors, ropes or machines: those are made from keys.

Checked on the official pages on 2026-12-31. Licences and prices change: read them again before you ship something.

| Model | Runs on | Download | Licence | How to use it |
|---|---|---|---|---|
| **SprongMotion-14M** (default) | any CPU | 33 MB | Apache-2.0 | `prybar animate setup`, and build the [helper](../tools/motion/README.md) |
| **NVIDIA Kimodo**, any system: [kimodo.cpp](https://github.com/localai-org/kimodo.cpp) | CPU, or AMD, NVIDIA and Intel cards through Vulkan | 5.5 to 9.3 GB | code Apache-2.0, model NVIDIA Open Model License, text encoder Meta Llama 3 licence | `prybar animate generate --provider kimodo` |
| **NVIDIA Kimodo**, on a Mac: [kimodo-mlx](https://github.com/ch1ppyone/kimodo-mlx) | Apple Silicon | 3.5 GB (Qwen text encoder) or 17.5 GB | code MIT, model NVIDIA Open Model License | make a BVH file, give it to prybar |
| **NVIDIA Kimodo**, [official](https://github.com/nv-tlabs/kimodo) | NVIDIA card, about 17 GB; under 3 GB with `TEXT_ENCODER_DEVICE=cpu` | large | code Apache-2.0, model NVIDIA Open Model License; its text encoder has Meta's Llama 3 licence | `--bvh --bvh_standard_tpose` (SOMA models only) makes a BVH file, give it to prybar |
| **Uthana** (online), Text to Motion 3.0 | their servers | none | paying customers own the results; without paying, commercial use needs a prominent credit | `--provider uthana` with your API key, 0.10 USD per second of motion |
| **Meshy** `swift` (online) | their servers | none | see [their terms](https://www.meshy.ai/terms-of-use) | `--provider meshy` with your API key and a paid plan, 3 credits per clip |

## By computer

| | CPU only | NVIDIA card | AMD card |
|---|---|---|---|
| **Windows** | SprongMotion, or kimodo.cpp (slow) | kimodo.cpp with Vulkan, or the official Kimodo | kimodo.cpp with Vulkan |
| **Linux** | SprongMotion, or kimodo.cpp (slow) | the official Kimodo, or kimodo.cpp with Vulkan | kimodo.cpp with Vulkan |
| **Mac, Apple Silicon** | SprongMotion | - | - (Apple graphics: kimodo-mlx) |
| **Mac, Intel** | SprongMotion | - | - |

Uthana and Meshy work everywhere. kimodo.cpp has no ready-made download: you build it, with its [Windows guide](https://github.com/localai-org/kimodo.cpp/blob/HEAD/docs/how_to_setup_with_unreal_in_windows.md) or the Linux steps on its page. On an Apple M4, someone measured 95 to 245 seconds for a 5 second clip on the CPU: expect minutes without a graphics card.

## Which one

- **Start with SprongMotion.** It is free, small and offline. Its author says to expect misses: try several seeds or other words.
- **Kimodo for harder motions.** It is much larger (282 million parameters against 20) and learned from 700 hours of motion capture. The official program can also follow poses and paths; kimodo.cpp cannot yet. It covers walking, gestures, everyday actions, game combat, dancing and moods; its authors say sports outside its data, such as a baseball swing, come out badly.
- **An online service** if you want nothing to install. Your prompt is sent to that company; your model never is. Uthana's [terms](https://uthana.com/terms) say that it may train on prompts and results, and that results may not be used to train a competing motion model.

We have not measured which gives the best result. Try the same prompt on two of them.

## Set up Kimodo (kimodo.cpp)

prybar runs the program `kmd-generate` that you built. It downloads and builds nothing for it.

1. Build it as its page or the Windows guide says, with Vulkan for a graphics card.
2. Get the weights with its script: `python scripts/download_gguf_weights.py --output . --model soma-rp-v1.1`. Read the licences first.
3. Name the three files with full paths in prybar's config file (`prybar --json games` prints where it is). On Windows use single quotes: `'E:\kimodo\kmd-generate.exe'`. The DLLs of ggml must be beside the program or in `PATH`.

```toml
[motion.kimodo]
program = "/opt/kimodo/build/release/kmd-generate"
model = "/opt/kimodo/models/kimodo-soma-rp-v1.1-f32.gguf"
text = "/opt/kimodo/Llama-3-Kimodo-Q8_0.gguf"
```

4. `prybar animate generate "a person waves" --provider kimodo --like body.mdl -o clips`

1 to 10 seconds, one clip unless you give `--seeds`. A clip that takes more than an hour is stopped. The weights are read again for every clip.

## Use an online service

Put your own key in the environment, `UTHANA_API_KEY` or `MESHY_API_KEY`. It is never an argument, and prybar neither stores nor prints it.

```sh
prybar animate generate "a person waves" --provider uthana --seconds 5 --like body.mdl -o clips        # tells what is sent and the price, sends nothing
prybar animate generate "a person waves" --provider uthana --seconds 5 --like body.mdl -o clips --yes  # orders it
```

- Uthana: 4 to 10 seconds. Meshy: 2 to 10 in steps of 0.5, prompts up to 400 letters.
- One clip unless you give `--seeds`; each one costs. There is no real seed: the same number gives another clip.
- An order is never sent twice. While one runs, `<name>_s<seed>.ordered.txt` beside the clip names the job. When something fails after the order, the file stays and the same call is refused: look at the service's site, then delete the file to order again.
- When Uthana is busy a clip can take half an hour.

Both providers and Kimodo were tested against stand-ins only, not yet with a real key or a real build.

## Limits of all of them

- Human bodies only: no creatures, no machines.
- Assume no usable fingers and no grip on objects. Hands on a weapon or a rope are added by prybar afterwards.
- Feet can slide. prybar reports it.

## Not recommended

- **Tencent HY-Motion 1.0** needs 24 to 26 GB of video memory, and its licence does not apply in the European Union, the United Kingdom and South Korea: neither the model nor its results may be used there.
- **Meshy `prime`** has the same three regions excluded, for the results too.
- **Kimodo SMPL-X** has a research licence. Use the SOMA models.

## Any other tool

Anything that writes a BVH file of a human works, motion capture too: `"base": { "bvh": "wave.bvh" }`.
