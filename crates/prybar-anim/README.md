# prybar-anim

Animations for Source models from a short description in JSON. Pure: no
disk, no network. It knows bones, times and turns, and no kinds of objects:
a door, a reload and a wave are the same thing here.

- `rig::describe(ir, stand)`: bones with their place and axes, what they
  probably are, limbs, loose parts that go together (what to put in
  `follow`), the axes bones turn around or slide along, the sequences.
- `Spec::parse(json)`, then `bake(ir, &spec)`: one pose per frame, every bone
  relative to its parent and roots in model space. `prybar_scene::pose::store`
  turns that into what a model stores.

- `deliver((&mut ir, all), &spec, &baked)`: the sequence in the model, over the one of the same name.
- `Known::new(ir)`: the model with what its own sequences tell of it; made
  once. `Clip::baked(ir, &baked)` or `Clip::of(ir, sequence)`: one motion.
- `beats::beats(&known, &clip, name, events)`: the motion as a table.
- `check::check(&known, &clip, own)`: what is probably wrong with it.
- `spec::SCHEMA`: the format with examples, as JSON (`prybar animate schema`).

## Format

Units, seconds, degrees. Axes are those of `render --ruler` and `measure`.
Unknown fields are errors.

```json
{ "v": 1, "name": "check", "seconds": 2.0, "fps": 30, "end": "base",
  "base": { "sequence": "idle", "frame": 0 },
  "names": { "gun": "Box05", "mag": "Object11", "left": "Bip01 L Hand" },
  "follow": [ { "bones": ["Object04", "mag"], "to": "gun" },
              { "bones": ["mag"], "to": "left", "from": 0.5, "till": 1.4 },
              { "bones": ["mag"], "to": "gun", "from": 1.4, "seat": 0.1 } ],
  "keys": [ { "t": 0.4, "ease": "out", "bone": "gun",
              "turn": { "axis": "x", "deg": -20 }, "in": "model" } ] }
```

| Field | Meaning |
|---|---|
| `v`, `name` | `1`, and the name of the sequence. |
| `seconds` | Length. Optional when the base is a whole sequence. |
| `fps` | Frames per second written, 1 to 120. The base sequence's rate, else 30. |
| `loop` | `true`: ends as it starts. |
| `end` | `"stay"` (default) or `"base"`: back in the base pose at the end. |
| `base` | Bind pose when absent. `sequence` alone plays all of it; with `frame` it is that still pose, with `speed` it plays faster, with `"fit": true` it takes exactly `seconds`. |
| `names` | Short names for bones. `model` and `parent` are taken. |
| `follow` | `bones` go where `to` goes (a bone, or `model` to stay in place), `from` / `till` in seconds. They keep the place they have when it starts (from 0: the place the base has them in, even if a key moves `to` at once) and stay where they are when it stops, so nothing jumps. Of two at once the later counts. `"keep": "motion"` lets their own motion in the base go on; `seat` is the time in which they slide to where the base has them on `to`. |
| `keys` | `t`, `bone`, and at least one of `turn`, `move`, `at`. |
| `events` | `t` and one of `sound` (a sound script name), `name` (`muzzle_flash`, `eject_brass` or an `AE_...` name) or `id` (a number); the last two take `options`. Absent: those of the replaced sequence stay. |
| `activity`, `fade_in`, `fade_out` | As in a QC. Absent: as in the replaced sequence, else none, 0.2 and 0.2. |

A key:

| Field | Meaning |
|---|---|
| `turn` | `{"axis": "x", "deg": 20}`, or a list done in that order. The axis is `x`, `y`, `z`, one of them with `-`, or `[x, y, z]`. |
| `move` | `[x, y, z]` units along the axes. |
| `at` | A position instead of an amount, in the model unless `in` says otherwise. |
| `in` | Whose axes: `model`, `parent` or a bone. The bone's own when absent. |
| `ease` | How it gets here from the key before: `linear`, `in`, `out`, `inout` (default), `hold` (waits, then jumps), `snap` (fast, slightly too far, back). |

Amounts count from the pose the bone would have without keys, not from the
key before: to stay somewhere, repeat the key. A bone starts without any
offset unless it has a key at 0. Turns and moves of a bone go their own ways.

## Order

For each bone, after those it depends on: its base pose on its parent, or
what it follows; then its keys on top. So keys on a slide work while it
follows a gun that turns. Two bones that depend on each other are an error
that names both.

## Checks

Warnings with a time, a bone, a number and what to try. Most compare with the
model's own sequences, so a model with few of them gets fewer checks.

| Check | Found when |
|---|---|
| `jump` | a bone moves 3 units or 25 degrees between two frames, 6 times more than before and after |
| `loop_gap` | a loop ends 0.4 units or 4 degrees from where it starts |
| `not_back` | a few bones stay away while most come back |
| `foot_slide` | a standing foot goes 6 units; the even speed of a walk on the spot is taken off |
| `floor` | a foot, knee or hand is 1.5 units lower than ever, and below z 0 |
| `lost_grip` | what a hand carries shifts 0.6 units or 12 degrees in it |
| `left_behind` | a loose part stays in the air while its group moves away |
| `wrong_bend` | an elbow or knee bends against its usual way |
| `past_range` | a joint of a body is 75 degrees from every pose of 10 or more sequences |
| `frozen` | nothing moves (made clips only) |
| `out_of_view` | what a view model holds leaves the picture and stays out for 0.3 s |
| `crossing` | a finger joint is 0.6 units deeper in the box around a held part than in any sequence |

They were set on the sequences of real models: of the 377 of one character that
are no layers 21 have a finding (poses put in a row, falls and throws, feet
that do slide, a hand that ends elsewhere); of the 7 of a pistol 2, for a slide
and a hammer that end where they did not start.

## Limits

60 s, 120 fps, 4096 frames, 128 bones, 1000 keys, 256 follows, 256 names, 16 MiB.
Frames are computed in double precision without the C library's trigonometry
and rounded to six digits, so they are the same on every system.
