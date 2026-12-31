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
5. **Preview**, first with `--plain`: the shapes are easier to read. Read `problems` in the answer before you open the picture: every warning and check, one a line, and most of them cannot be seen in it. An empty list does not mean that it is good. Then open the picture. For each row of the table, write down what you see and in which cell: right **direction**? right **amount**? does it **come back**? does the hand **touch** what it holds? "Looks good" is not an answer.
6. **Look close** wherever something is taken, put in or let go, and wherever it moves fast. A note in `report.notes` that begins with "Between the cells" means the strip hides a movement: `--from 0.8 --till 1.3 --strip 8 --view=+x --focus <x,y,z> --span 16 --plain`.
7. **Fix the worst thing, preview again.** Then **read the speeds** (`beats --spec`, MCP `"beats": true`) against "Timing and weight", then the small movement and the settle.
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
- **Fast things are fast**: a blow, a slide, a hit take 1 to 3 frames.
- **The end settles**: back in the base pose at about 90 % of the time, the rest nearly still.
- **Out of the picture is a tool.** An empty magazine falls out of view, the hand comes back with "another" one. Same bone.
- **Turn the work towards the eye.** The player sees a pistol from behind and above, so the arm hides the well, the base and the falling magazine. Tip the opening 15 to 45 degrees towards the free hand and lift the weapon before something goes in or out.
- **A wait is not a hold.** While the other hand is out of the picture, let the weapon sink, tip and come up again to meet it. Compare the total turn and the still time with the reference: the own reload of the Glock used below turns it by 260 degrees in all and leaves it still for 5 % of the time.
- **A mistake reads in five parts**: a contact beside the goal that stops dead, a knock through both hands on that frame, 0.1 to 0.2 s of nothing, a short way back with a new angle on both sides, then the same move again, harder. Find where the parts touch first (`--focus` on the edge, from the side); one that slides in anyway looks like a glitch.

## Timing and weight

A clip with the right poses still looks like a machine when things move at one speed. Only three things do: a machine that runs, something on a line held by hands, and the turn and sideways flight of what was thrown. **All that a hand, a body or a spring moves speeds up and slows down, and hardly ever the same at both ends.**

- **Decide which side is longer.** Into a blow: slow, then fastest at the hit (`"in"`). Out of a blow, a shot, a draw: fastest in the first frame, then a long way home (`"out"`). Heavy: long to start and long to stop. Light: starts at once. A stock pistol draw turns by 590 degrees a second in its first 0.1 s, then 260, then 140; its shot is furthest back after 1 frame and takes 0.4 s to come home.
- **Not the same smooth step on everything**: that is the second way to look like a machine. In 2400 moves of stock clips the fastest moment lies anywhere from 10 to 80 % of the move, and a move is near its top speed for a third of its time. `inout` gives 50 % and 45 %, each time.
- **Say it with a curve** where the names are too weak: `"ease": [x1, y1, x2, y2]`, two handles as in CSS or a graph editor, x is time and y the way.

| Curve | For |
|---|---|
| `[0.1, 0.7, 0.2, 1]` | thrown out, long settle: recoil, draw, a hand that lets go |
| `[0.7, 0, 0.9, 0.4]` | slow start, still fast at the end: a blow, something heavy that falls over |
| `[0.6, 0, 0.2, 1]` | heavy: gathers, goes, lands softly |
| `[0.4, -0.3, 0.6, 1]` | draws back first |
| `[0.2, 0.8, 0.4, 1.15]` | goes too far and comes back |

- **A key is a stop** when the ease before it ends slowly and the one after it starts slowly. For a place to pass through, end with `"in"` and go on with `"out"`, or use `through`.
- **Wind-up, too far, back, a little too far, still**: each swing smaller and shorter than the one before (10 degrees, then 3, then 1; 0.12 s, then 0.1 s).
- **Overlap.** Give hand, wrist, weapon, fingers and loose parts their own times. What leads sets out 2 to 4 frames before the rest and stops first; the loose end stops last. Two things that are fixed to each other do start together.
- **Arcs.** A hand goes around, not straight: `through`, or a key off the line.
- **Contrast.** A fast move needs a hold before or after it, and a hold still breathes: 1 or 2 degrees, slowly.
- **Spins and swings.** A thing whose weight is off the pivot is fast when the weight is low and slow when it goes over the top: a pistol on a finger goes from 1550 degrees a second down to 990 and back up to 1250 within a turn. A push starts it, each turn is slower than the last, and the hand that stops it gives way by some 10 degrees in the direction of the spin.
- **A thrown thing falls for real**: 386 inches a second for each second in a view model (up 7 inches and back in 0.38 s), 600 units in the world. Too fast to see? Slow the whole picture down, or let the camera follow; never the thing alone.
- **If a script writes a key for each frame** with `linear`, the curve it samples has to have all of this. Do not sample a smooth step.

Before and after, a pistol that spins three times around a finger in 1.1 s, degrees a second every 0.1 s. An animator called the first one "too linear"; `check` calls it `even_speed`:

```text
before   270   550  1070  1270  1290  1240  1210  1200  1160  1160   660
after    580  1050  1210  1360  1490  1090  1080  1210   840   680   450
```

**The hand and its elbow are one pose.** For every contact look at the line from the forearm over the wrist to the knuckles. Decide where the forearm can come from, then point the fingers away from there, not the other way round. A hand that reaches over something needs its elbow out to the side and up: `roll` on the reach, and a key on the clavicle if the shoulder is out of the picture. While the hand works: bent under 30 degrees, twisted under 60 from how it hangs. `bent_wrist` tells the worst ones.

## Traps

- **`keys` count from the pose without keys. `reach` goes on from the reach before.** In `keys`, `"deg": 20` twice stays at 20. In `reach`, `"turn"` of 20 twice is 40, and `"move"` adds up too. To come back, do not work out the difference: use `"like": {"sequence": "idle", "frame": 0}` or `"like": {"t": 0}`. An `at` without `turn` keeps the direction of the reach before.
- **A turn is around the bone's own axes unless you say `"in"`.** The z of a door bone may lie flat, and the door falls over like a flap, without a warning. Write `"in": "model"`, or take the axis from `moves` in the rig.
- **Which way is plus**, with `"in": "model"`, for a model that looks along -y as most do: `x` minus = the front goes up. `y` plus = the top tips to the model's left. `z` plus = the front goes to the model's left. Check the `axes` of the rig if yours looks elsewhere.
- **Loose parts.** Many weapons have no hierarchy. Copy the groups that the rig lists under `follow` into your spec, or the gun leaves without its slide.
- **Taking something**: the reach to it needs `"from"` and `"till"` at the same moment, the moment its `follow` to the hand starts. With no `till` it is a circle, which is an error.
- **"stays 2.5 units short of its goal"** means that the hand does not touch what it takes, and carries it at a distance. Move the goal closer to the shoulder.
- **`till` goes back in its own `blend`**, 0.15 s if you give none: an arm that drops like a stone. For a slow way home leave `till` out and end with `"like": {"sequence": "idle", "frame": 0}` and a `blend` of 0.4 to 0.6.
- **A hand that changes sides goes through the weapon** halfway, as its way is straight. Give it a place 4 units out to the side on the way there and on the way back, and look at the cells between.
- **How a hand is turned**: say it with `face`, not with a `turn` you guess. The rig gives `fingers` and `palm` of each hand in its own axes (`limbs`). On a ValveBiped they are `x` and `-y`, so `"face": [{"axis": "x", "to": "-y"}, {"axis": "-y", "to": "z"}]` points the fingers to the front with the palm up. The first is exact, the second as near as can be, so put first what matters most.
- **A key that moves nothing**: the part you see may not hang on that bone, or hang there only in another choice of a body group. `problems` says so. Look with `--bodygroup`.
- **An elbow that `jump`s** went through where the arm cannot be. Move the place on the way out to the side by a few units, until the check is quiet.
- **Sound names** come from the `events` of the model's own sequences or from the user. prybar does not know if a name exists.
- **The picture of a strip does not follow the bone.** `--focus` stays where the bone was at the first moment. A flat colour: you are inside something, look from the other side (`--view=-y`).
- **Pink and black** is a texture that was not found, not your fault. `--plain` hides it.

### What the player sees

Look at every view model with `--view eye`: the player's own eye, with perspective. What is dark is off a 16:9 screen.

```sh
prybar --json animate preview reload.json --like v_pistol.mdl -o fp.png --strip 12 --view eye
```

MCP: `"preview": {"strip": 12, "views": ["eye"]}`. The weapon's `ViewModelFOV` is 54 unless its script says otherwise: `eye:62`. For distances use `--view=+y` and the others, which have no perspective.

## Starting numbers

Only when no reference is found. Measured with `beats` on a pistol (Glock, Workshop) and the Half-Life 2 crowbar. Two weapons are not a rule.

| What | Time | Amount |
|---|---|---|
| Pistol reload | 2.2 s: magazine out at 16 %, in at 52 %, slide at 74 %, idle from 90 % | gun turns up to 50 degrees and moves 3.5 units |
| Pistol draw | 0.9 s, there after 0.5 s | comes from 20 units away, turned by 100 degrees |
| Shot | 0.6 s: furthest back after 1 frame, home at 0.4 s | gun 2.5 units back, 14 degrees up |
| Slide of a shot | back in 1 frame, home in 4 | 1.5 units |
| Crowbar blow in first person | 0.5 to 0.7 s, the hit at 0.13 s, **no wind-up** | hand travels 17 units and turns by 95 degrees |

A blow with a wind-up (0.15 s) reads better from outside, but feels late to the player who clicked. In first person leave it out, as the recipe below does.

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

Inspect: show one side, then the other, with a small turn going on during each look. For the second side the right elbow comes out (`roll`), or the wrist would be wrung.

```json
{ "v": 1, "name": "inspect", "seconds": 3.2, "fps": 30, "end": "base", "activity": "ACT_VM_FIDGET",
  "base": {"sequence": "idle", "frame": 0},
  "names": {"gun": "Box05", "left": "Bip01 L Hand", "right": "Bip01 R Hand"},
  "follow": [
    {"bones": ["Object04", "Box07", "Object11", "Object012", "Object013"], "to": "gun"} ],
  "reach": [
    {"bone": "right", "to": "gun"},
    {"bone": "right", "to": "gun", "roll": 45, "from": 1.65, "blend": 0.5},
    {"bone": "right", "to": "gun", "like": {"t": 0}, "from": 2.7, "blend": 0.55},
    {"bone": "left", "to": "gun", "till": 0.15},
    {"bone": "left", "at": [9, -6, -10], "from": 0.6, "blend": 0.42},
    {"bone": "left", "to": "gun", "like": {"sequence": "idle", "frame": 0}, "from": 2.75, "blend": 0.45} ],
  "keys": [
    {"t": 0.12, "bone": "gun", "in": "model", "move": [0, -0.3, -0.4], "turn": [{"axis": "x", "deg": 3}, {"axis": "y", "deg": 2}, {"axis": "z", "deg": 0}]},
    {"t": 0.65, "bone": "gun", "in": "model", "move": [1.5, 2, 1.6], "turn": [{"axis": "x", "deg": -22}, {"axis": "y", "deg": 48}, {"axis": "z", "deg": 28}]},
    {"t": 1.15, "bone": "gun", "in": "model", "move": [1.6, 2.1, 1.8], "turn": [{"axis": "x", "deg": -26}, {"axis": "y", "deg": 54}, {"axis": "z", "deg": 32}]},
    {"t": 1.65, "bone": "gun", "in": "model", "move": [0.8, 2, 1.6], "turn": [{"axis": "x", "deg": -24}, {"axis": "y", "deg": -39}, {"axis": "z", "deg": 4}]},
    {"t": 2.15, "bone": "gun", "in": "model", "move": [0.7, 2.1, 1.8], "turn": [{"axis": "x", "deg": -28}, {"axis": "y", "deg": -44}, {"axis": "z", "deg": 1}]},
    {"t": 2.7, "bone": "gun", "in": "model", "move": [0, 0.2, 0.3], "turn": [{"axis": "x", "deg": -4}, {"axis": "y", "deg": 3}, {"axis": "z", "deg": 1}]},
    {"t": 2.95, "bone": "gun", "in": "model", "move": [0, 0, -0.1], "turn": [{"axis": "x", "deg": 1}, {"axis": "y", "deg": -1}, {"axis": "z", "deg": 0}]},
    {"t": 3.15, "bone": "gun", "in": "model", "move": [0, 0, 0], "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}]} ] }
```

## Swing

A blow from right to left with a crowbar, as the stock ones: no wind-up, the hit at 0.13 s. The key sits on the bone at the elbow, so the turn makes the arc. The hand reaches for the bone that holds the bar.

```json
{ "v": 1, "name": "swing_left", "seconds": 0.75, "fps": 30, "end": "base", "activity": "ACT_VM_PRIMARYATTACK", "fade_in": 0.05,
  "base": {"sequence": "idle01", "frame": 0},
  "names": {"arm": "ValveBiped.HandControlRotGrandmaR", "grip": "ValveBiped.HandControlRotR", "hand": "ValveBiped.Bip01_R_Hand"},
  "events": [
    {"t": 0.03, "sound": "Weapon_Crowbar.Single"} ],
  "reach": [
    {"bone": "hand", "to": "grip"} ],
  "keys": [
    {"t": 0, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0]},
    {"t": 0.13, "bone": "arm", "in": "model", "ease": "in", "turn": [{"axis": "x", "deg": 50}, {"axis": "y", "deg": 50}, {"axis": "z", "deg": 40}], "move": [2, -5, 7]},
    {"t": 0.2, "bone": "arm", "in": "model", "ease": "linear", "turn": [{"axis": "x", "deg": 65}, {"axis": "y", "deg": 72}, {"axis": "z", "deg": 50}], "move": [4, -3, 3]},
    {"t": 0.32, "bone": "arm", "in": "model", "ease": "out", "turn": [{"axis": "x", "deg": 70}, {"axis": "y", "deg": 80}, {"axis": "z", "deg": 50}], "move": [1, -1, -1]},
    {"t": 0.5, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 12}, {"axis": "y", "deg": 30}, {"axis": "z", "deg": 8}], "move": [0, 0, -1]},
    {"t": 0.66, "bone": "arm", "in": "model", "ease": "out", "turn": [{"axis": "x", "deg": -2}, {"axis": "y", "deg": -3}, {"axis": "z", "deg": 0}], "move": [0, 0.3, 0.4]},
    {"t": 0.75, "bone": "arm", "in": "model", "ease": "inout", "turn": [{"axis": "x", "deg": 0}, {"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}], "move": [0, 0, 0]} ] }
```

Look at it with `--view eye --from 0 --till 0.4`: the head of the weapon must cross the picture before 0.2 s, not just drop. That it is out of the picture from 0.25 to 0.4 s is as in the stock ones. If your weapon has no bone at the elbow, key the weapon and give `at` with `through`: places on the curve, at even speed.

## One arm of a body

Wave, then point ahead (Kleiner). The hand goes to places in the model, the elbow is solved, `face` turns it. Chest and hips go along, or he looks like a puppet.

```json
{ "v": 1, "name": "wave_point", "seconds": 3.4, "fps": 30, "end": "base",
  "base": {"sequence": "idle_subtle", "frame": 0},
  "names": {"hand": "ValveBiped.Bip01_R_Hand", "chest": "ValveBiped.Bip01_Spine2", "head": "ValveBiped.Bip01_Head1", "hips": "ValveBiped.Bip01_Pelvis"},
  "reach": [
    {"bone": "ValveBiped.Bip01_L_Foot"},
    {"bone": "ValveBiped.Bip01_R_Foot"},
    {"bone": "hand", "at": [-14, -9, 65], "face": [{"axis": "x", "to": [0.35, 0, 1]}, {"axis": "-y", "to": "-y"}], "from": 0.55, "blend": 0.55},
    {"bone": "hand", "at": [-20, -8.5, 63.5], "face": [{"axis": "x", "to": [-0.45, 0, 1]}, {"axis": "-y", "to": "-y"}], "from": 0.78, "blend": 0.23},
    {"bone": "hand", "at": [-14, -9, 65.5], "face": [{"axis": "x", "to": [0.35, 0, 1]}, {"axis": "-y", "to": "-y"}], "from": 1.0, "blend": 0.22},
    {"bone": "hand", "at": [-19.5, -8.5, 63.5], "face": [{"axis": "x", "to": [-0.4, 0, 1]}, {"axis": "-y", "to": "-y"}], "from": 1.24, "blend": 0.24},
    {"bone": "hand", "at": [-15, -9, 64.5], "face": [{"axis": "x", "to": [0.2, 0, 1]}, {"axis": "-y", "to": "-y"}], "from": 1.5, "blend": 0.26},
    {"bone": "hand", "at": [-9, -13, 52], "face": [{"axis": "x", "to": [0, -1, 0.5]}, {"axis": "-y", "to": "x"}], "from": 1.8, "blend": 0.28},
    {"bone": "hand", "at": [-9, -23.2, 56], "face": [{"axis": "x", "to": "-y"}, {"axis": "-y", "to": "-z"}], "from": 2.0, "blend": 0.18, "ease": "out", "till": 2.75},
    {"bone": "hand", "like": {"sequence": "idle_subtle", "frame": 0}, "from": 3.3, "blend": 0.6} ],
  "hand": [
    {"t": 0.45, "bone": "hand", "shape": "open"},
    {"t": 1.6, "bone": "hand", "shape": "open"},
    {"t": 1.9, "bone": "hand", "shape": "fist"},
    {"t": 1.9, "bone": "hand", "shape": "open", "only": ["ValveBiped.Bip01_R_Finger1"]},
    {"t": 2.75, "bone": "hand", "shape": "fist"},
    {"t": 2.75, "bone": "hand", "shape": "open", "only": ["ValveBiped.Bip01_R_Finger1"]},
    {"t": 3.2, "bone": "hand", "shape": "base"} ],
  "keys": [
    {"t": 0.5, "bone": "chest", "in": "model", "turn": [{"axis": "y", "deg": 4}, {"axis": "z", "deg": 0}]},
    {"t": 1.0, "bone": "chest", "in": "model", "turn": [{"axis": "y", "deg": 6}, {"axis": "z", "deg": 2}]},
    {"t": 1.6, "bone": "chest", "in": "model", "turn": [{"axis": "y", "deg": 3}, {"axis": "z", "deg": -8}]},
    {"t": 2.0, "bone": "chest", "in": "model", "ease": "out", "turn": [{"axis": "y", "deg": 0}, {"axis": "z", "deg": 14}]},
    {"t": 2.7, "bone": "chest", "in": "model", "turn": [{"axis": "y", "deg": 0}, {"axis": "z", "deg": 11}]},
    {"t": 3.3, "bone": "chest", "in": "model", "turn": [{"axis": "y", "deg": 0}, {"axis": "z", "deg": 0}]},
    {"t": 0.5, "bone": "hips", "in": "model", "move": [1.2, 0, -0.4]},
    {"t": 1.6, "bone": "hips", "in": "model", "move": [1.4, 0.8, -0.8]},
    {"t": 2.05, "bone": "hips", "in": "model", "move": [0.4, -2, -0.6]},
    {"t": 2.7, "bone": "hips", "in": "model", "move": [0.4, -1.7, -0.5]},
    {"t": 3.35, "bone": "hips", "in": "model", "move": [0, 0, 0]} ] }
```

- A pointing hand is two shapes at the same time: `fist` for all, `open` with `only` for the index.
- Pick up something from the floor: the same, with `reach` for both feet and `keys` that take the hips down and turn the chest. The arm alone is too short.

Feet that must stand while the hips move: `{"bone": "L Foot"}` in `reach`, nothing else.


## A player's gesture, and a clip in both views

A reload or a wave that other players see plays over standing, walking and crouching. Tried by mixing it with stock poses, not in the game.

- **Base**: the stock aiming pose of the hold type, as a still: `idle_revolver` for a pistol in two hands, `idle_pistol` for one hand. The sequences are in the `$includemodel` file and are found from the player model. First and last frame are that pose.
- **`"weights"`**: `{"Spine": 0.2, "Spine1": 0.6, "Spine2": 0.9, "Spine4": 1}` with full bone names, as the stock reloads. Hips and legs stay free. Below the bone with 1 the hands keep their places on each other exactly; what a hand does at the hip does not, so leave some air there.
- **Two animations of one event**: write the contact times once and use them in the specs of both the view model and the body. Sounds go in one of the two only.
- **Seen from metres away**: fewer moves and larger ones, weapon pulled in by 6 to 8 units and turned further than in first person, head and chest go along (he looks down at the work, then up before the end). Bring the weapon down to the chest before a hand works on top of it, or the arm hides the face.
- **The weapon hangs on the right hand.** Work out its place there first, from the script that draws it, and look at the grip from both sides: a hand beside the grip looks right from one side only.
- **What changes hands** is there twice in the world model, once on each hand, and body groups show one of them. The swap goes unseen when both are in the same place on that frame.

## Whole body with hands on something

A clip for the body, hands closed on a line in front of it, palms up.

```json
{ "v": 1, "name": "hold_line",
  "base": {"bvh": "clip.bvh", "from": 0, "till": 2},
  "names": {"left": "ValveBiped.Bip01_L_Hand", "right": "ValveBiped.Bip01_R_Hand"},
  "reach": [
    {"bone": "left", "at": [1, -14.5, 45], "point": [2.9, -1.1, 0.2], "face": [{"axis": "-y", "to": "z"}, {"axis": "x", "to": [-0.6, -0.8, 0]}], "from": 0.4, "blend": 0.4},
    {"bone": "right", "at": [-1, -12, 44], "point": [2.9, -1.1, -0.2], "face": [{"axis": "-y", "to": "z"}, {"axis": "x", "to": [0.9, -0.5, 0]}], "from": 0.4, "blend": 0.4} ],
  "hand": [
    {"t": 0.4, "bone": "left", "shape": "fist"},
    {"t": 0.4, "bone": "right", "shape": "fist"} ] }
```

- Write the place of the hands first: `at` is where the thing lies, `point` is where it lies in the palm, in the axes of the hand. Then turn the hand with `face`. Then the fingers.
- `"shape": "fist"` is the most closed hand in all sequences of the model, shared files too. If `problems` says that the fingers hardly move, it has none: close the finger joints with `keys`, 35, 85 and 70 degrees from the palm outwards, and look at the grip close up.
- Two `past_range` checks on the wrists stay here and are real: the clip turns the chest while the hands stay. Turn the hands less, or take a calmer clip.
- The clip never keeps a hand on a line. Use it for the body only.
- A walk: `"in_place": true` and `"loop": true`. `source.speed` in the answer is how fast the entity must move.

## Rope

Hand over hand. A rope in the hands is usually a model of its own, so there are two specs with the same `seconds` and `fps`. First the body; hips and chest work with the arms.

```json
{ "v": 1, "name": "pull_rope", "seconds": 2.2, "fps": 30, "loop": true,
  "names": {"left": "ValveBiped.Bip01_L_Hand", "right": "ValveBiped.Bip01_R_Hand", "hips": "ValveBiped.Bip01_Pelvis", "chest": "ValveBiped.Bip01_Spine2"},
  "reach": [
    {"bone": "ValveBiped.Bip01_L_Foot", "move": [1.5, -9, 0]},
    {"bone": "ValveBiped.Bip01_R_Foot", "move": [-2.5, 8, 0], "turn": {"axis": "z", "deg": -28}},
    {"bone": "left", "at": [0, -17.5, 44.2], "point": [2.9, -1.1, 0.2], "face": [{"axis": "-y", "to": "z"}, {"axis": "x", "to": [-0.6, -0.8, 0]}], "from": 0, "blend": 0},
    {"bone": "left", "at": [0, -8.26, 44.2], "point": [2.9, -1.1, 0.2], "from": 1.27, "blend": 1.27, "ease": "linear"},
    {"bone": "left", "at": [0, -17.5, 44.2], "point": [2.9, -1.1, 0.2], "through": [[5, -13.5, 49]], "from": 2.2, "blend": 0.93},
    {"bone": "right", "at": [0, -9.5, 44.2], "point": [2.9, -1.1, -0.2], "face": [{"axis": "-y", "to": "z"}, {"axis": "x", "to": [0.9, -0.5, 0]}], "from": 0, "blend": 0},
    {"bone": "right", "at": [0, -8.26, 44.2], "point": [2.9, -1.1, -0.2], "from": 0.17, "blend": 0.17, "ease": "linear"},
    {"bone": "right", "at": [0, -17.5, 44.2], "point": [2.9, -1.1, -0.2], "through": [[-5, -13.5, 49]], "from": 1.1, "blend": 0.93},
    {"bone": "right", "like": {"t": 0}, "from": 2.2, "blend": 1.1, "ease": "linear"} ],
  "hand": [
    {"t": 0, "bone": "left", "shape": "fist"},
    {"t": 0, "bone": "right", "shape": "fist"} ],
  "keys": [
    {"t": 0, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 0.55, "bone": "hips", "in": "model", "move": [0, 3.5, -5], "turn": {"axis": "x", "deg": -9}},
    {"t": 1.1, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 1.65, "bone": "hips", "in": "model", "move": [0, 3.5, -5], "turn": {"axis": "x", "deg": -9}},
    {"t": 2.2, "bone": "hips", "in": "model", "move": [0, 1.5, -4.3], "turn": {"axis": "x", "deg": -5}},
    {"t": 0, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": -10}},
    {"t": 1.1, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": 10}},
    {"t": 2.2, "bone": "chest", "in": "model", "turn": {"axis": "z", "deg": -10}} ] }
```

Then the rope, 24 bones of 5.36 units along y, on the same line at the same speed:

```json
{ "v": 1, "name": "rope_pulled", "seconds": 2.2, "fps": 30,
  "chain": [
    {"from": "rope1", "to": "rope24", "floor": 1, "damping": 0.2, "pins": [{"bone": "rope1"}, {"bone": "rope15", "till": 1.27}, {"bone": "rope16", "till": 0.17}, {"bone": "rope17", "till": 0.17}, {"bone": "rope13", "from": 1.1}, {"bone": "rope14", "from": 1.1}]} ],
  "keys": [
    {"t": 0, "bone": "rope1", "in": "model", "at": [0, -92.45, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope1", "in": "model", "at": [0, -76.45, 44.2], "ease": "linear"},
    {"t": 0, "bone": "rope15", "in": "model", "at": [0, -17.5, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope15", "in": "model", "at": [0, -1.5, 44.2], "ease": "linear"},
    {"t": 0, "bone": "rope16", "in": "model", "at": [0, -12.14, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope16", "in": "model", "at": [0, 3.86, 44.2], "ease": "linear"},
    {"t": 0, "bone": "rope17", "in": "model", "at": [0, -6.79, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope17", "in": "model", "at": [0, 9.21, 44.2], "ease": "linear"},
    {"t": 0, "bone": "rope13", "in": "model", "at": [0, -28.21, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope13", "in": "model", "at": [0, -12.21, 44.2], "ease": "linear"},
    {"t": 0, "bone": "rope14", "in": "model", "at": [0, -22.86, 44.2], "ease": "hold"},
    {"t": 2.2, "bone": "rope14", "in": "model", "at": [0, -6.86, 44.2], "ease": "linear"} ] }
```

Look at both in one picture (MCP: `"other": {"model": ..., "spec": {...}}` beside `specs`):

```sh
prybar --json animate preview pull_rope.json --like body.mdl --other rope.mdl --other-spec rope_pulled.json -o both.png --strip 9 --plain
```

- Draw one line in space and one speed first (here 8 units in 1.1 s). While a hand holds, its `at` runs along that line with `"ease": "linear"`, and so do the keys of the pinned bones. Different eases pull the rope out of the hand.
- A pin without `to` keeps its bone on its own keys, for as long as a hand is there. Pinned bones lie as far apart as they do in the model. The far end gets a key and a pin too; leave a little slack (0.02 units here), more makes it sag away from the hand that reaches for it.
- The body is a loop, the rope is not: it has moved on by 16 units at the end, and `loop` would pull it back. Repeat it with a longer spec, or let the far end run off where nobody looks.
- In a loop, the last frame has the same places and keys as the first. For a hand: `"like": {"t": 0}`.
- In the game both stand in the same place and start together. A weapon that is bonemerged needs no spec: `--other weapon.mdl` alone puts its bones on those of the same name.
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

The handle of this door is another choice of its body group: `--bodygroup` shows it. In the game a `prop_door_rotating` turns by itself, so a sequence that turns the door is for a door that a script or a `prop_dynamic` plays.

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
- Things do not collide, except a `chain` with its `floor`, and **nothing tells you**: a hand in the chest, a rope through a leg, a magazine through the slide. Look for it, from two sides.
- Fingers are not solved: they do not close until they touch. They come from the model's own sequences or from keys, so a thick thing is gripped too tightly and a thin one too loosely.
- A body moved only by its arms looks stiff. Move hips and chest by hand, or take a motion file.
- The free end of a rope does not come back to where it began, so a `loop` pulls it there in its last 0.25 s.
- A motion file is for bodies with two legs. No creatures.
- At most 60 s, 1000 keys and 128 bones. A sequence does not move the entity: the game does.
- Nobody here has seen it in the game. The preview has no recoil of the camera, no view bob, no perspective of the player.
