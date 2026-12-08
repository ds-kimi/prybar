# Reskin a model

A tutorial for agents and people: change how a Source model looks without recompiling it. Every step has the CLI call and the MCP tool. MCP paths are absolute.

## How a model finds its pixels

1. The `.mdl` names materials (`Oil_Drum001c`) and the folders to search (`$cdmaterials`, e.g. `models/props_c17/`).
2. A skin family is one row of the model's skin table: for each material slot, which material to draw. Skin 0 is the default; "the second skin" is skin 1.
3. Only the slots in `used_slots` are drawn by a mesh. The other columns of a family are leftovers of the table: ignore them.
4. Each material is a `.vmt` text file under `materials/`. It names textures: `$basetexture` (the colour), `$bumpmap` (normal map), masks.
5. Each texture is a `.vtf` file: pixels plus format (DXT1, DXT5...), mipmaps and flags.
6. The game loads loose files and addons before its own packages. A folder that holds `materials/<same path>.vtf` replaces the stock texture: no MDL change, no compile.
7. So reskinning = write new `.vtf` files at the right paths into an addon folder, check them with a render, ship the folder.

## The loop

1. **List** the skins: `prybar --json skin list <model>` (MCP `list_skins {"model": ...}`). Read `families`, `used_slots` and, per material, `families` (which skins draw it), `textures` (size, format, flags) and `alpha_role`.
2. **Render before**: `prybar --json render <model> -o before.png --skin 1` (MCP `render_model {"model", "out", "skin": 1, "inline": true}`). `report.missing` must be empty, or the pink/black checker is a missing file, not a colour.
3. **Extract**: `prybar --json skin extract <model> -o <work>` (MCP `extract_skins {"model", "out"}`). The work folder gets `skin<N>/<Material>.png` per skin family, `<Material>_uv.png` (wireframe of the triangles that use it, for orientation; never edit it) and `skin.json`. The extract result lists, per family, the PNG `files` to edit.
4. **Edit** only the PNGs of the family you were asked to change, in place, same file name, same width and height. A person uses any image editor. An agent with a shell writes a short script, for example Python with Pillow:

   ```python
   from PIL import Image, ImageOps
   p = "/abs/work/skin1/Oil_Drum001c.png"
   im = Image.open(p).convert("RGBA")
   alpha = im.getchannel("A")                      # keep the alpha channel as it was
   tinted = ImageOps.colorize(ImageOps.grayscale(im), (0, 0, 20), (60, 90, 200))
   tinted = tinted.convert("RGBA"); tinted.putalpha(alpha); tinted.save(p)
   ```

   Colorizing the grayscale keeps the dirt, rust and edges of the original; flat-filling the image loses them. No Pillow: `python3 -m pip install --user pillow`, or ImageMagick `magick p.png -colorspace gray +level-colors "#000014,#3c5ac8" p.png`.
5. **Status**: `prybar --json skin status <work>` (MCP `skin_status {"dir"}`). `changed` must list your files, `ok` must be true. Errors (not a power of two, unreadable) block the file; warnings (alpha changed where `alpha_role` is not `none`) mean you probably broke a mask.
   No image tool at hand: `prybar --json skin replace <work> skin0/body.png new.png` puts any picture in place of a work file, `skin revert <work> skin0/body.png` undoes every edit to it (MCP `edit_skin_file {"dir", "file", "action": "replace" | "revert", "image", "confirm": true}`).
6. **Apply**: `prybar --json skin apply <work> -o <addon>` (MCP `apply_skins {"dir", "out"}`). Default mode `replace`: original material paths, encoded like the original VTF (version, format, flags, mips). `built` lists the files written; `skipped` must be empty.
7. **Render after**: the same render with `--with <addon>` (MCP `"with": "/abs/addon"`). The override folder is searched first, so this shows exactly what the game will show. Compare with the before render.
8. **Check what ships**: `prybar --json deps <model> --with <addon>`: your textures have the addon folder as origin.
9. **Ship**: GMod reads the folder as is from `garrysmod/addons/<name>/`. Or pack it: `prybar pack <addon> -o skin.vpk` (MCP `pack_package`); a `.gma` needs an `addon.json` in the folder first (see `usecases.md`). A model of your own that should ship with its new skin: `prybar bundle <model> --with <addon> -o out.gma` (MCP `bundle_model {"inputs", "out", "with"}`) packs the model and everything it needs, your built textures in place of the originals. Then `publish --dry-run` before `publish`.

## Replace or variant

- `replace` (default): the addon overrides the stock texture everywhere that material is used, in every map and for every player who has the addon. Right for "make skin 1 blue".
- `variant` (`--mode variant --suffix blue`, MCP `"mode": "variant", "suffix": "blue"`): new `<material>_blue` VMT and VTF next to the originals, which stay untouched. The result's `how_to_use` and `qc` say how to use them: in GMod `Entity:SetSubMaterial(<slot>, "<path>")`, or a new `$texturegroup` family through decompile and compile. Right when the original must keep existing.

## Mistakes to avoid

- **Editing the wrong family.** "Second skin" is skin 1, the folder `skin1/`. Check the material's `families` in `list_skins` before editing.
- **Changing the size by accident.** Keep width and height. A higher power of two (1024 for a 512) is allowed; anything else is refused by `status` (error) and skipped by `apply`.
- **Painting over a mask alpha.** When `alpha_role` is `envmap_mask`, `phong_mask` or `selfillum_mask`, the alpha is shine or glow, not transparency. Keep it (copy it back as in the script). `transparency` and `alphatest` mean holes: keep them unless asked.
- **Editing `_uv.png`.** It is a guide; it is never built.
- **Re-extracting over your edits.** `extract` keeps existing PNGs; `--overwrite` (MCP `overwrite` + `confirm`) throws edits away.
- **Shared textures.** A texture used by several families is written once and listed under each: changing it changes all of them. Use `variant` if only one skin must change.
- **Writing into the game.** `apply` writes only into `-o`; never point it at the game's own folder or a package.
- **Shipping files that are not yours.** The addon must contain only your new textures, not decompiled models or stock files. Do not publish other people's work.

## Single textures

To replace one texture without a model: `prybar --json texture new.png -o out.vtf --like original.vtf` (MCP `encode_texture {"input", "out", "like"}`). `like` copies version, format, flags and mips from the original. See `textures.md`.
