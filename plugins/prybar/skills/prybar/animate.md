# Make an animation

For anything with bones: a reload, a swing, a door, a wave, a rope, a tail. You write a spec (JSON), look at pictures of it, fix it, and prybar writes the sequence. What has no bones gets them first.

MCP names are in brackets. Both ways do the same.

| Step | CLI | MCP |
|---|---|---|
| What the model has | `prybar --json animate rig <mdl> --sequence <s> --frame <n>` | `describe_rig {"model", "sequence", "frame"}` |
| How a real one moves | `prybar --json animate beats <mdl> --sequence <s>` | `describe_rig {"model", "what": "beats", "sequence"}` |
| The format, every field | `prybar animate schema` | `describe_rig {"what": "format"}` |
| Look, write nothing | `prybar --json animate preview <spec> --like <mdl> -o look.png` | `animate_model {"model", "specs": [{...}], "preview": {...}}` |
| Deliver | `prybar --json animate make <spec>... --like <mdl> -o <dir>` | the same call with `"out"` |

## The loop

Copy this list and tick it off.

1. **Read the rig, in the pose you start from.** Give `--sequence idle --frame 0` (your base), not nothing: without it you get the bind pose, whose places can be 50 units off. Never assume bone names or axes.
2. **Read two or three real ones** of the same kind with `beats`: first in this model, else in the user's games (`prybar --json find <word> -g <game> --ext mdl`, MCP `find_files`). Write down total time, the largest turn, the time of each sound, how long it holds still. For the direction of a turn, call `rig` at the frame where it is largest and compare the `axes` with those of frame 0. No reference found: tell the user, and use "Starting numbers" below.
3. **Write a table before any key**: time, what moves, who holds it, sound. Compare it with the reference: same share of the time for each part?
4. **Write the big poses only**: base, `follow`, keys of the thing that leads, `reach` for the hands. Every number comes from `rig`, `measure`, `beats` or the user. You are not sure which way an axis turns: try it with 20 degrees and look.
5. **Preview.** Read `warnings` and `checks`, then open the picture. For each row of the table, write down what you see and in which cell: right **direction**? right **amount**? does it **come back**? does the hand **touch** what it holds? "Looks good" is not an answer.
6. **Look close** wherever something is taken, put in or let go: `--from 0.8 --till 1.3 --strip 8 --view=+x --focus <x,y,z> --span 16 --plain`.
7. **Fix the worst thing, preview again.** Then timing, then the small movement and the settle.
8. **Put it beside the reference**: `--compare <sequence>`. Is it as big? Is it still for longer?
9. **Stop after 5 rounds.** Show the user the best one (`--gif`) and say what is still wrong with it.
10. **Deliver** (last section). Ask before you compile into a game folder.

## What makes it look right

- **A small move against the direction first**, then the move, then a little too far, then back. Three keys instead of one.
- **Nothing is ever quite still.** Two keys with the same pose more than 0.3 s apart look dead. Let the second go on by 2 to 5 degrees.
- **Big enough.** First tries are too timid. The gun of a stock reload turns by 50 degrees. Measure, then match.
- **Not all at once.** The hand leaves, then the gun tilts. The slide moves while the hand is already on its way.
- **The hand leads, the body follows**, 0.05 to 0.1 s later.
- **Contact shows on both.** On the frame where the magazine goes in, the sound plays and the gun jumps: a key 0.05 to 0.1 s after with `"ease": "out"`.
- **Hold is exact.** What is held moves with `follow`, never with keys that imitate the hand.
- **Fast things are fast**: a blow, a slide, a hit take 1 to 3 frames. `"ease": "in"` into an impact, `"out"` away from it.
- **The end settles**: back in the base pose at about 90 % of the time, the rest nearly still.
- **Out of the picture is a tool.** An empty magazine falls out of view, the hand comes back with "another" one. Same bone.

## Traps

- **`keys` count from the pose without keys. `reach` goes on from the reach before.** In `keys`, `"deg": 20` twice stays at 20. In `reach`, `"turn"` of 20 twice is 40, and `"move"` adds up too. To come back, do not work out the difference: use `"like": {"sequence": "idle", "frame": 0}` or `"like": {"t": 0}`. An `at` without `turn` keeps the direction of the reach before.
- **A turn is around the bone's own axes unless you say `"in"`.** The z of a door bone may lie flat, and the door falls over like a flap, without a warning. Write `"in": "model"`, or take the axis from `moves` in the rig.
- **Which way is plus**, with `"in": "model"`, for a model that looks along -y as most do: `x` minus = the front goes up. `y` plus = the top tips to the model's left. `z` plus = the front goes to the model's left. Check the `axes` of the rig if yours looks elsewhere.
- **Loose parts.** Many weapons have no hierarchy. Copy the groups that the rig lists under `follow` into your spec, or the gun leaves without its slide.
- **Taking something**: the reach to it needs `"from"` and `"till"` at the same moment, the moment its `follow` to the hand starts. With no `till` it is a circle, which is an error.
- **"stays 2.5 units short of its goal"** means that the hand does not touch what it takes, and carries it at a distance. Move the goal closer to the shoulder.
- **An elbow that `jump`s** went through where the arm cannot be. Move the place on the way out to the side by a few units, until the check is quiet.
- **Sound names** come from the `events` of the model's own sequences or from the user. prybar does not know if a name exists.
- **The picture of a strip does not follow the bone.** `--focus` stays where the bone was at the first moment. A flat colour: you are inside something, look from the other side (`--view=-y`).
- **Pink and black** is a texture that was not found, not your fault. `--plain` hides it.

### What the player sees

A view model has the player's eye at 0,0,0. Look from behind it and cut off what is behind the eye:

```sh
prybar --json animate preview reload.json --like v_pistol.mdl -o fp.png --strip 12 --view=+y --focus 0,-12,-3 --span 24 --slice 11
```

MCP: `"preview": {"strip": 12, "views": ["+y"], "focus": "0,-12,-3", "span": 24, "slice": 11}`. For a long weapon `--focus 0,-20,-6 --span 50 --slice 19`: the slice is the distance from the focus to the eye, less 1. This view has no perspective: near things are larger in the game. What is lower than about 0.6 times its distance from the eye is out of the picture.

## Starting numbers

Only when no reference is found. Measured with `beats` on a pistol (Glock, Workshop) and the Half-Life 2 crowbar. Two weapons are not a rule.

| What | Time | Amount |
|---|---|---|
| Pistol reload | 2.2 s: magazine out at 16 %, in at 52 %, slide at 74 %, idle from 90 % | gun turns up to 50 degrees and moves 3.5 units |
| Pistol draw | 0.9 s, there after 0.5 s | comes from 20 units away, turned by 100 degrees |
| Shot | 0.6 s: furthest back after 1 frame, home at 0.4 s | gun 2.5 units back, 14 degrees up |
| Slide of a shot | back in 1 frame, home in 4 | 1.5 units |
| Crowbar blow in first person | 0.5 to 0.7 s, the hit at 0.13 s, **no wind-up** | hand travels 17 units and turns by 95 degrees |

A blow with a wind-up (0.15 s) reads better from outside, but feels late to the player who clicked. Ask, or say which you made.

## Which way to make it

| Asked for | Way |
|---|---|
| A weapon in the hands, a machine, a door, a creature | `keys`, with `follow` and `reach` |
| One arm of a body: point, wave, press | `reach` from an idle pose |
| A whole body: walk, fall, sit, dance | a motion file: `"base": {"bvh": ...}` |
| A body that holds something | the motion file, with `reach` on top for the hands |
| A rope, cable, chain, tail, strap | `chain` |
| A variation of what is there | `"base": {"sequence": "reload", "speed": 1.3}` with keys on top |

A motion file comes from motion capture or from `prybar --json animate generate "a person sits down" --like <mdl> -o clips` (`generate_motion`). Look at every clip it makes: few findings do not mean that it shows what was asked. Not set up: show the user what `animate setup` says and download only after a yes. Other models and prices: `docs/motion-models.md`.

# Recipes

Each was run as it stands on the model named with it. **The names, places and axes are of that model.** Take the structure, and your own numbers from your own rig. The sound names of the crowbar, the doors and the fridge were not checked.

## Reload

Tactical, with a round in the chamber, on a Glock where every part is a loose bone. The magazine drops free, moves to where the left hand can get it while nobody sees it, and comes back as the new one.

```json
{ "v": 1, "name": "reload_tac", "seconds": 2.1, "fps": 30, "end": "base", "activity": "ACT_VM_RELOAD",
  "base": {"sequence": "idle", "frame": 0},
  "names": {"gun": "Box05", "slide": "Object04", "mag": "Object11", "round": "Object012", "left": "Bip01 L Hand", "right": "Bip01 R Hand"},
  "events": [
    {"t": 0.05, "sound": "Tiggthemaste_glock.cloth"},
    {"t": 0.33, "sound": "Tiggthemaste_glock.magout"},
    {"t": 1.13, "sound": "Tiggthemaste_glock.magin"},
    {"t": 1.75, "sound": "Tiggthemaste_glock.cloth"} ],
  "follow": [
    {"bones": ["slide", "Box07", "Object013", "round", "mag"], "to": "gun"},
    {"bones": ["mag"], "to": "model", "from": 0.33},
    {"bones": ["mag"], "to": "left", "from": 0.8, "till": 1.2},
    {"bones": ["mag"], "to": "gun", "from": 1.2, "seat": 0} ],
  "reach": [
    {"bone": "right", "to": "gun"},
    {"bone": "left", "to": "gun", "till": 0.08, "blend": 0.1},
    {"bone": "left", "at": [11, -9, -11], "from": 0.5, "blend": 0.4, "ease": "inout"},
    {"bone": "left", "to": "mag", "like": {"sequence": "reload", "frame": 35}, "from": 0.8, "till": 0.8, "blend": 0.3},
    {"bone": "left", "to": "gun", "like": {"sequence": "reload", "frame": 43}, "from": 1.1, "blend": 0.27},
    {"bone": "left", "to": "gun", "like": {"sequence": "reload", "frame": 48}, "from": 1.2, "till": 1.27, "blend": 0.08, "ease": "in"},
    {"bone": "left", "to": "gun", "like": {"sequence": "idle", "frame": 0}, "from": 1.55, "blend": 0.26} ],
  "hand": [
    {"t": 0.08, "bone": "left", "shape": "base"},
    {"t": 0.2, "bone": "left", "shape": {"sequence": "reload", "frame": 7}},
    {"t": 0.75, "bone": "left", "shape": {"sequence": "reload", "frame": 35}},
    {"t": 1.1, "bone": "left", "shape": {"sequence": "reload", "frame": 43}},
    {"t": 1.25, "bone": "left", "shape": {"sequence": "reload", "frame": 48}},
    {"t": 1.5, "bone": "left", "shape": "base"} ],
  "keys": [
    {"t": 0.33, "bone": "mag", "move": [0, 0, 0]},
    {"t": 0.56, "bone": "mag", "move": [0, 0, -10], "ease": "in"},
    {"t": 0.74, "bone": "mag", "move": [-8, -5, -7]},
    {"t": 1.2, "bone": "mag", "move": [0, 0, 0], "ease": "hold"},
    {"t": 0, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0], "in": "model"},
    {"t": 0.14, "bone": "gun", "ease": "out", "turn": [{"axis": "x", "deg": -11}, {"axis": "y", "deg": -5}, {"axis": "z", "deg": 4}], "move": [-0.4, 1.6, 1.1], "in": "model"},
    {"t": 0.3, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -3}, {"axis": "y", "deg": 4}, {"axis": "z", "deg": 5}], "move": [-1.2, 1.5, 0.2], "in": "model"},
    {"t": 0.38, "bone": "gun", "ease": "out", "turn": [{"axis": "x", "deg": -25}, {"axis": "y", "deg": 12}, {"axis": "z", "deg": 4}], "move": [-1.2, 1, 0], "in": "model"},
    {"t": 0.55, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": 3}, {"axis": "y", "deg": 9}, {"axis": "z", "deg": 0}], "move": [-1.2, -0.3, -1.2], "in": "model"},
    {"t": 0.75, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -2}, {"axis": "y", "deg": 9}, {"axis": "z", "deg": 6}], "move": [-1.3, 0, -0.2], "in": "model"},
    {"t": 0.95, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -25}, {"axis": "y", "deg": -12}, {"axis": "z", "deg": 14}], "move": [-1.2, 0.6, 1.4], "in": "model"},
    {"t": 1.13, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -30}, {"axis": "y", "deg": -38}, {"axis": "z", "deg": 20}], "move": [-1, 1.6, 1.3], "in": "model"},
    {"t": 1.2, "bone": "gun", "ease": "out", "turn": [{"axis": "x", "deg": -24}, {"axis": "y", "deg": -41}, {"axis": "z", "deg": 14}], "move": [-1, 1.8, 1.9], "in": "model"},
    {"t": 1.3, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -31}, {"axis": "y", "deg": -20}, {"axis": "z", "deg": 4}], "move": [-1.6, 2.1, 2.1], "in": "model"},
    {"t": 1.5, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -34}, {"axis": "y", "deg": -5}, {"axis": "z", "deg": 3}], "move": [-1.4, 2.1, 1.6], "in": "model"},
    {"t": 1.68, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": -24}, {"axis": "y", "deg": -7}, {"axis": "z", "deg": 4}], "move": [-1.2, 1.4, 1.5], "in": "model"},
    {"t": 1.9, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": 2}, {"axis": "y", "deg": 1}, {"axis": "z", "deg": -1}], "move": [0, -0.2, -0.25], "in": "model"},
    {"t": 2.05, "bone": "gun", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0], "in": "model"} ] }
```

How the magazine changes hands, for any thing that drops and is replaced:

1. It follows the gun; from 0.33 the `model`, so it no longer moves with the gun. A key in its own axes lets it fall (`"ease": "in"`, things that fall speed up).
2. Out of view, a second key puts it where the hand can reach.
3. At 0.8 the hand is on it (`like` a frame where the original holds it) and it follows the hand. Its key stays as it is.
4. At 1.2 it follows the gun with `"seat": 0` (exactly where the base has it), and in the same moment its key jumps to zero with `"ease": "hold"`.

No reload in the model to borrow the grip from: find the place of the hand with `at` and `point`, as for the rope, and look close.

## Draw and inspect

A draw starts out of the picture, comes up too far, dips, settles. `fade_in` is 0, or it blends with the weapon before.

```json
{ "v": 1, "name": "draw_slow", "seconds": 1.1, "fps": 30, "end": "base", "activity": "ACT_VM_DRAW", "fade_in": 0,
  "base": {"sequence": "idle", "frame": 0},
  "names": {"gun": "Box05", "left": "Bip01 L Hand", "right": "Bip01 R Hand"},
  "events": [
    {"t": 0.05, "sound": "Tiggthemaste_glock.cloth"} ],
  "follow": [
    {"bones": ["Object04", "Box07", "Object11", "Object012", "Object013"], "to": "gun"} ],
  "reach": [
    {"bone": "right", "to": "gun"},
    {"bone": "left", "at": [7, -4, -13], "from": 0, "blend": 0},
    {"bone": "left", "to": "gun", "like": {"sequence": "idle", "frame": 0}, "from": 0.62, "blend": 0.38, "ease": "out"} ],
  "keys": [
    {"t": 0, "bone": "gun", "in": "model", "ease": "linear", "move": [-3, 3, -11], "turn": [{"axis": "x", "deg": 50}, {"axis": "y", "deg": 20}]},
    {"t": 0.3, "bone": "gun", "in": "model", "ease": "out", "move": [-1, 1, 0.5], "turn": [{"axis": "x", "deg": -14}, {"axis": "y", "deg": -8}]},
    {"t": 0.5, "bone": "gun", "in": "model", "ease": "inout", "move": [0.2, -0.4, -0.3], "turn": [{"axis": "x", "deg": 3}, {"axis": "y", "deg": 3}]},
    {"t": 0.66, "bone": "gun", "in": "model", "ease": "out", "move": [0, 0.5, 0.15], "turn": [{"axis": "x", "deg": -3}, {"axis": "y", "deg": -1}]},
    {"t": 0.95, "bone": "gun", "in": "model", "ease": "inout", "move": [0, 0, 0], "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}]} ] }
```

Inspect: show one side, then the other, with a small turn going on during each look.

```json
{ "v": 1, "name": "inspect", "seconds": 3.2, "fps": 30, "end": "base", "activity": "ACT_VM_FIDGET",
  "base": {"sequence": "idle", "frame": 0},
  "names": {"gun": "Box05", "left": "Bip01 L Hand", "right": "Bip01 R Hand"},
  "follow": [
    {"bones": ["Object04", "Box07", "Object11", "Object012", "Object013"], "to": "gun"} ],
  "reach": [
    {"bone": "right", "to": "gun"},
    {"bone": "left", "to": "gun", "till": 0.15},
    {"bone": "left", "at": [9, -6, -10], "from": 0.6, "blend": 0.42},
    {"bone": "left", "to": "gun", "like": {"sequence": "idle", "frame": 0}, "from": 2.75, "blend": 0.45} ],
  "keys": [
    {"t": 0.12, "bone": "gun", "in": "model", "move": [0, -0.3, -0.4], "turn": [{"axis": "x", "deg": 3}, {"axis": "y", "deg": 2}, {"axis": "z", "deg": 0}]},
    {"t": 0.65, "bone": "gun", "in": "model", "move": [1.5, 2, 1.6], "turn": [{"axis": "x", "deg": -22}, {"axis": "y", "deg": 48}, {"axis": "z", "deg": 28}]},
    {"t": 1.15, "bone": "gun", "in": "model", "move": [1.6, 2.1, 1.8], "turn": [{"axis": "x", "deg": -26}, {"axis": "y", "deg": 54}, {"axis": "z", "deg": 32}]},
    {"t": 1.65, "bone": "gun", "in": "model", "move": [0.8, 2, 1.6], "turn": [{"axis": "x", "deg": -24}, {"axis": "y", "deg": -46}, {"axis": "z", "deg": -14}]},
    {"t": 2.15, "bone": "gun", "in": "model", "move": [0.7, 2.1, 1.8], "turn": [{"axis": "x", "deg": -28}, {"axis": "y", "deg": -52}, {"axis": "z", "deg": -18}]},
    {"t": 2.7, "bone": "gun", "in": "model", "move": [0, 0.2, 0.3], "turn": [{"axis": "x", "deg": -4}, {"axis": "y", "deg": 3}, {"axis": "z", "deg": 1}]},
    {"t": 2.95, "bone": "gun", "in": "model", "move": [0, 0, -0.1], "turn": [{"axis": "x", "deg": 1}, {"axis": "y", "deg": -1}, {"axis": "z", "deg": 0}]},
    {"t": 3.15, "bone": "gun", "in": "model", "move": [0, 0, 0], "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}]} ] }
```

## Swing

A blow from right to left with a crowbar. The key sits on the bone at the elbow, so the turn makes the arc. The hand reaches for the bone that holds the bar.

```json
{ "v": 1, "name": "swing_left", "seconds": 0.85, "fps": 30, "end": "base", "activity": "ACT_VM_PRIMARYATTACK", "fade_in": 0.05,
  "base": {"sequence": "idle01", "frame": 0},
  "names": {"arm": "ValveBiped.HandControlRotGrandmaR", "grip": "ValveBiped.HandControlRotR", "hand": "ValveBiped.Bip01_R_Hand"},
  "events": [
    {"t": 0.2, "sound": "Weapon_Crowbar.Single"} ],
  "reach": [
    {"bone": "hand", "to": "grip"} ],
  "keys": [
    {"t": 0, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0]},
    {"t": 0.15, "bone": "arm", "in": "model", "ease": "out", "turn": [{"axis": "x", "deg": -22}, {"axis": "y", "deg": -22}, {"axis": "z", "deg": -14}], "move": [-1, 3, 2]},
    {"t": 0.28, "bone": "arm", "in": "model", "ease": "in", "turn": [{"axis": "x", "deg": 8}, {"axis": "y", "deg": 62}, {"axis": "z", "deg": 28}], "move": [5, -3, 2]},
    {"t": 0.38, "bone": "arm", "in": "model", "ease": "linear", "turn": [{"axis": "x", "deg": 34}, {"axis": "y", "deg": 98}, {"axis": "z", "deg": 46}], "move": [8, 0, -3]},
    {"t": 0.5, "bone": "arm", "in": "model", "ease": "out", "turn": [{"axis": "x", "deg": 42}, {"axis": "y", "deg": 104}, {"axis": "z", "deg": 44}], "move": [5, 3, -7]},
    {"t": 0.72, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 4}, {"axis": "y", "deg": -4}, {"axis": "z", "deg": -3}], "move": [0, 0.5, -1]},
    {"t": 0.85, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0]} ] }
```

Look for the arc in the first person view: the head of the weapon must cross the picture, not just drop. If your weapon has no bone at the elbow, key the weapon and give `at` with `through`: places on the curve, at even speed.

## One arm of a body

Wave (Kleiner). The hand goes to places in the model, the elbow is solved.

```json
{ "v": 1, "name": "wave_keys", "seconds": 2.4, "fps": 30, "end": "base",
  "base": {"sequence": "idle_subtle", "frame": 0},
  "reach": [
    {"bone": "ValveBiped.Bip01_R_Hand", "at": [-13, -9, 64], "from": 0.6, "blend": 0.6, "turn": [{"axis": "x", "deg": -150}]},
    {"bone": "ValveBiped.Bip01_R_Hand", "at": [-18, -9, 64], "from": 0.85, "blend": 0.22},
    {"bone": "ValveBiped.Bip01_R_Hand", "at": [-11, -9, 64], "from": 1.1, "blend": 0.22},
    {"bone": "ValveBiped.Bip01_R_Hand", "at": [-18, -9, 64], "from": 1.35, "blend": 0.22},
    {"bone": "ValveBiped.Bip01_R_Hand", "at": [-13, -9, 64], "from": 1.6, "blend": 0.22, "till": 1.7} ],
  "hand": [
    {"t": 0.6, "bone": "ValveBiped.Bip01_R_Hand", "shape": "open"},
    {"t": 1.7, "bone": "ValveBiped.Bip01_R_Hand", "shape": "open"},
    {"t": 2.3, "bone": "ValveBiped.Bip01_R_Hand", "shape": "base"} ] }
```

Feet that must stand while the hips move: `{"bone": "L Foot"}` in `reach`, nothing else.

## Whole body with hands on something

A clip for the body, hands on a line in front of it, fingers closed by keys.

```json
{ "v": 1, "name": "hold_line",
  "base": {"bvh": "clip.bvh", "from": 0, "till": 2},
  "names": {"left": "ValveBiped.Bip01_L_Hand", "right": "ValveBiped.Bip01_R_Hand"},
  "reach": [
    {"bone": "left", "at": [1, -14.5, 45], "point": [2.9, -1.1, 0.2], "turn": {"axis": [-0.395, 0.89, 0.228], "deg": 152}, "from": 0.4, "blend": 0.4},
    {"bone": "right", "at": [-1, -12, 44], "point": [2.9, -1.1, -0.2], "turn": {"axis": [-0.278, -0.958, -0.068], "deg": 144.3}, "from": 0.4, "blend": 0.4} ],
  "keys": [
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger1", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger11", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger12", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger2", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger21", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger22", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger3", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger31", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger32", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger4", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger41", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger42", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger0", "turn": [{"axis": "y", "deg": -32}, {"axis": "z", "deg": 12}]},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger01", "turn": {"axis": "z", "deg": 22}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger02", "turn": {"axis": "z", "deg": 38}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger1", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger11", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger12", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger2", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger21", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger22", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger3", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger31", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger32", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger4", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger41", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger42", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger0", "turn": [{"axis": "y", "deg": 32}, {"axis": "z", "deg": 12}]},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger01", "turn": {"axis": "z", "deg": 22}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger02", "turn": {"axis": "z", "deg": 38}} ] }
```

- Write the place of the hands first: `at` is where the thing lies, `point` is where it lies in the palm, in the axes of the hand. Then turn the hand. Then the fingers.
- `hand` with `"shape": "fist"` is the most closed hand in the model's own sequences. A body without weapon animations has none: close the finger joints with `keys`, as here, and look at the grip close up. Try two or three grips side by side.
- Two warnings stay here. The left hand is 0.13 units short, which nobody sees. `past_range` on the wrists is real: the clip turns the chest while the hands stay. Turn the hands less, or take a calmer clip.
- The clip never keeps a hand on a line. Use it for the body only.
- A walk: `"in_place": true` and `"loop": true`. `source.speed` in the answer is how fast the entity must move.

## Rope

Hand over hand, a loop. This is the body; hips and chest work with the arms.

```json
{ "v": 1, "name": "pull_rope", "seconds": 2.2, "fps": 30, "loop": true,
  "names": {"left": "ValveBiped.Bip01_L_Hand", "right": "ValveBiped.Bip01_R_Hand", "hips": "ValveBiped.Bip01_Pelvis", "chest": "ValveBiped.Bip01_Spine2"},
  "reach": [
    {"bone": "ValveBiped.Bip01_L_Foot", "move": [1.5, -9, 0]},
    {"bone": "ValveBiped.Bip01_R_Foot", "move": [-2.5, 8, 0], "turn": {"axis": "z", "deg": -28}},
    {"bone": "left", "at": [0, -17.5, 44.4], "point": [2.9, -1.1, 0.2], "turn": {"axis": [-0.395, 0.89, 0.228], "deg": 152}, "from": 0, "blend": 0},
    {"bone": "left", "at": [0, -8.5, 43.5], "point": [2.9, -1.1, 0.2], "from": 1.27, "blend": 1.27},
    {"bone": "left", "at": [0, -17.5, 44.4], "point": [2.9, -1.1, 0.2], "through": [[5, -13.5, 49]], "from": 2.2, "blend": 0.93},
    {"bone": "right", "at": [0, -9.3, 43.6], "point": [2.9, -1.1, -0.2], "turn": {"axis": [-0.278, -0.958, -0.068], "deg": 144.3}, "from": 0, "blend": 0},
    {"bone": "right", "at": [0, -8.5, 43.5], "point": [2.9, -1.1, -0.2], "from": 0.17, "blend": 0.17, "ease": "out"},
    {"bone": "right", "at": [0, -17.5, 44.4], "point": [2.9, -1.1, -0.2], "through": [[-5, -13.5, 49]], "from": 1.1, "blend": 0.93},
    {"bone": "right", "like": {"t": 0}, "from": 2.2, "blend": 1.1} ],
  "keys": [
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger1", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger11", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger12", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger2", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger21", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger22", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger3", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger31", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger32", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger4", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger41", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger42", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger0", "turn": [{"axis": "y", "deg": -32}, {"axis": "z", "deg": 12}]},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger01", "turn": {"axis": "z", "deg": 22}},
    {"t": 0, "bone": "ValveBiped.Bip01_L_Finger02", "turn": {"axis": "z", "deg": 38}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger1", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger11", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger12", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger2", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger21", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger22", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger3", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger31", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger32", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger4", "turn": {"axis": "z", "deg": -35}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger41", "turn": {"axis": "z", "deg": -85}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger42", "turn": {"axis": "z", "deg": -70}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger0", "turn": [{"axis": "y", "deg": 32}, {"axis": "z", "deg": 12}]},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger01", "turn": {"axis": "z", "deg": 22}},
    {"t": 0, "bone": "ValveBiped.Bip01_R_Finger02", "turn": {"axis": "z", "deg": 38}},
    {"t": 0, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 0.55, "bone": "hips", "in": "model", "move": [0, 3.5, -5], "turn": {"axis": "x", "deg": -9}},
    {"t": 1.1, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 1.65, "bone": "hips", "in": "model", "move": [0, 3.5, -5], "turn": {"axis": "x", "deg": -9}},
    {"t": 2.2, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 0, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": -10}},
    {"t": 1.1, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": 10}},
    {"t": 2.2, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": -10}} ] }
```

- In a loop, the last frame has the same places and keys as the first. For a hand: `"like": {"t": 0}`.
- The rope in its hands is usually a model of its own. Two models cannot share a sequence: make a second spec with the same `seconds` and `fps`, where bones of the rope get `keys` with `"at"` and `"in": "model"` at the same places and times as the hands, and a pin without `to` for as long as a hand holds: `{"bone": "rope15", "from": 0, "till": 1.27}`. In the game both stand in the same place and start together.
- Rope and hands in one model: `"pins": [{"bone": "rope6", "to": "L Hand", "till": 1}, {"bone": "rope9", "to": "R Hand", "from": 0.8}]`.

A rope that hangs, and is pulled once at the top:

```json
{ "v": 1, "name": "swing_free", "seconds": 3, "fps": 30,
  "chain": [
    {"from": "rope1", "to": "rope24", "damping": 0.15} ],
  "keys": [
    {"t": 0.4, "bone": "rope1", "ease": "inout", "move": [0, 14, 0], "in": "model"},
    {"t": 0.8, "bone": "rope1", "move": [0, 0, 0], "in": "model"} ] }
```

`stiffness` 0 is a rope, 0.3 a tail, 1 a rod. It collides with nothing but `floor`.

## Doors, levers, machines

The handle moves first, then the door; it goes a little too far and settles. `"in": "model"` makes z upright.

```json
{ "v": 1, "name": "open_wide", "seconds": 1.6, "activity": "ACT_DOOR_OPEN",
  "events": [
    {"t": 0.05, "sound": "DoorHandles.Unlocked1"},
    {"t": 0.3, "sound": "Doors.Move1"} ],
  "keys": [
    {"t": 0.2, "bone": "handle", "ease": "out", "turn": {"axis": "z", "deg": 45}},
    {"t": 0.5, "bone": "handle", "turn": {"axis": "z", "deg": 45}},
    {"t": 0.65, "bone": "handle", "ease": "out", "turn": {"axis": "z", "deg": 0}},
    {"t": 0.22, "bone": "door", "in": "model", "turn": {"axis": "z", "deg": 0}},
    {"t": 1.2, "bone": "door", "in": "model", "turn": {"axis": "z", "deg": 98}},
    {"t": 1.6, "bone": "door", "in": "model", "turn": {"axis": "z", "deg": 94}} ] }
```

What turns for ever: `"loop": true`, one key at the end with 360 degrees and `"ease": "linear"`.

```json
{ "v": 1, "name": "spin", "seconds": 1.5, "fps": 30, "loop": true,
  "keys": [
    {"t": 1.5, "bone": "blades", "ease": "linear", "turn": {"axis": "z", "deg": 360}} ] }
```

A drawer or a piston: `"move"` instead of `"turn"`. A door may leave the picture and may stay open: a check about that is meant.

## Creatures

Turn the body, let the tail lag behind. Feet that stand get a `reach` each, a tail gets a `chain` with `stiffness`. This one is a fish.

```json
{ "v": 1, "name": "tail_lag", "seconds": 2.0, "fps": 30,
  "base": {"sequence": "idle", "frame": 0},
  "keys": [
    {"t": 0, "bone": "Ichthyosaur.Body_Bone", "turn": {"axis": "z", "deg": 0}, "in": "model"},
    {"t": 0.4, "bone": "Ichthyosaur.Body_Bone", "turn": {"axis": "z", "deg": 30}, "in": "model"},
    {"t": 0.9, "bone": "Ichthyosaur.Body_Bone", "turn": {"axis": "z", "deg": -30}, "in": "model"},
    {"t": 1.3, "bone": "Ichthyosaur.Body_Bone", "turn": {"axis": "z", "deg": 0}, "in": "model"},
    {"t": 2.0, "bone": "Ichthyosaur.Body_Bone", "turn": {"axis": "z", "deg": 0}, "in": "model"} ],
  "chain": [
    {"from": "Ichthyosaur.TailBone1", "to": "Ichthyosaur.TailBone_7", "stiffness": 0.35, "damping": 0.2} ] }
```

A jump: down first (the hips go down over planted feet), then up, then down again after landing.

## A part without a bone

A fridge in one piece. First number the pieces: `prybar --json animate bones fridge.mdl -o pieces.png` (`describe_rig {"model", "what": "pieces"}`). Then a file with the bones:

```json
{ "v": 1,
  "bones": [
    {"name": "door", "take": [{"pieces": [2]}], "edge": ["-x", "-y"]},
    {"name": "drawer", "take": [{"pieces": [1]}], "edge": ["-x", "-y"]} ] }
```

Give it with `--bones bones.json` to `preview` and `make` (`"bones"` of `animate_model`). `edge` is the hinge: the sides of the box around the piece. A new bone has the axes of the model.

```json
{ "v": 1, "name": "open", "seconds": 1.2, "fps": 30,
  "events": [
    {"t": 0.05, "sound": "Doors.Move1"} ],
  "keys": [
    {"t": 0.9, "bone": "door", "ease": "inout", "turn": {"axis": "z", "deg": -110}},
    {"t": 1.2, "bone": "door", "turn": {"axis": "z", "deg": -104}} ] }
```

The axle of a wheel or a fan is a `pivot`:

```json
{ "v": 1,
  "bones": [
    {"name": "blades", "take": [{"pieces": [1, 2, 3, 4, 5, 6, 7]}], "pivot": [0, 0, 0]} ] }
```

A rope in one piece: `{"v": 1, "bones": [{"name": "rope", "chain": 16}]}`. Read `bones.warnings`: a collision in one hull stays closed when the door opens.

# Deliver

```sh
prybar --json animate make reload.json draw.json --like v_pistol.mdl -o work --lua
prybar --json animate make reload.json draw.json --like v_pistol.mdl -o work --lua --compile -g garrysmod
```

1. Give **all** new sequences of a model in one call. A later run without them is refused, as they would be lost.
2. A sequence with a name that the model has is replaced, all others stay. Ask which the user wants.
3. `--compile` writes the model into the game folder: ask first. Without it you deliver a project (QC, SMD), and say that no `.mdl` was built.
4. `activity` is what the game looks for: `ACT_VM_RELOAD`, `ACT_VM_DRAW`, `ACT_VM_PRIMARYATTACK`. Read what the old sequence had.
5. `--lua` writes an example that plays it in Garry's Mod. It was not tried in the game: say so.
6. Tell the user: which references you read, how many rounds, which warnings are left and why, what is not good yet.

# What cannot be done

- Faces: no flex animation.
- Things in one animation do not collide, except a `chain` with its `floor`. Look for parts that go through each other.
- Fingers are not solved: they come from the model's own sequences or from keys.
- A motion file is for bodies with two legs. No creatures.
- At most 60 s, 1000 keys and 128 bones. A sequence does not move the entity: the game does.
- Nobody here has seen it in the game. The preview has no recoil of the camera, no view bob, no perspective of the player.
