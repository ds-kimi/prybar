# Textures (VTF)

Short guide to the texture files Source reads, and how prybar writes them. For changing a model's look, start with `skins.md`.

## Read

- Header only: `prybar --json texture file.vtf --info` (MCP `texture_info {"file"}`): width, height, format, version, flags, mips, frames, faces, depth.
- Pixels: `prybar --json texture file.vtf -o out.png [--level N]`, or a model's material with `texture model.mdl --material models/props/crate01 -o out.png` (MCP `decode_texture`).

## Write

`prybar --json texture <image> -o <out.vtf> [--like orig.vtf] [--format auto|dxt1|dxt5|lossless|bgr888|bgra8888] [--version 2..5] [--mips N|--no-mips] [--normal] [--flag name] [--clear-flag name] [--resize pot] [--overwrite]` (MCP `encode_texture`, same names: `like`, `format`, `version`, `mips`, `normal`, `flags_set`, `flags_clear`, `resize`).

- Input: PNG, TGA, JPEG, BMP. PSD is not read: save PNG or TGA from Photoshop.
- Size: width and height must be powers of two (64, 128, 256, 512, 1024, 2048...), not necessarily equal. Anything else exits 4 with the nearest sizes; `--resize pot` resamples.
- `--like original.vtf`: copies version, format, flags and mip count. Use it every time a texture replaces another; options you pass still win.
- Changing only flags: give a `.vtf` as input; pixels are copied byte for byte. Animated, cubemap and volume VTFs can only be re-flagged this way, never re-encoded. Any encode option (`format`, `version`, `mips`, `normal`, `resize`, `like`) with a `.vtf` input is a usage error: decode it to PNG and encode that.

## Which format

| Format | Use | Size per pixel |
|---|---|---|
| DXT1 | opaque colour maps, most normal maps | 0.5 byte |
| DXT5 | colour with alpha (transparency, masks in alpha) | 1 byte |
| BGR888 | exact colours, no alpha (UI, gradients that band) | 3 bytes |
| BGRA8888 (`lossless`) | exact colours with alpha | 4 bytes |

`auto` picks DXT1 when every pixel is opaque, DXT5 otherwise. DXT1 drops alpha: the result's `notes` says so when that happens.

## Normal maps

Source normal maps are DirectX style (green points down). `--normal` sets the `normal` flag and filters mipmaps as vectors (renormalized), so lighting stays right at a distance. With `--like` on a normal map this is copied from the original.

## Flags worth knowing

`no_lod` (never drop to a lower mip on low settings), `clamp_s` / `clamp_t` (no tiling), `point_sample` (pixel art, no filtering), `anisotropic`, `pwl_corrected`, `normal`, `no_mip`, `one_bit_alpha`, `eight_bit_alpha`. Names or numbers (`0x200`) are both accepted; `texture_info` prints the names.
