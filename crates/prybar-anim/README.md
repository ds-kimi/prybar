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
- `Bvh::parse(bytes)`: a motion file, for `spec.base.clip`.
- `Known::new(ir)`: the model with what its own sequences tell of it; made
  once. `Clip::baked(ir, &baked)` or `Clip::of(ir, sequence)`: one motion.
- `beats::beats(&known, &clip, name, events)`: the motion as a table.
- `check::check(&known, &clip, own)`: what is probably wrong with it.
- `bones::pieces(ir, most)`: the connected pieces of the mesh. `BonesSpec::parse(json)`,
  then `bones::add(&mut ir, &spec)`: bones for parts of it, see below.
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
| `base` with `bvh` | A motion file instead of a sequence, see below. |
| `names` | Short names for bones. `model` and `parent` are taken. |
| `follow` | `bones` go where `to` goes (a bone, or `model` to stay in place), `from` / `till` in seconds. They keep the place they have when it starts (from 0: the place the base has them in, even if a key moves `to` at once) and stay where they are when it stops, so nothing jumps. Of two at once the later counts. `"keep": "motion"` lets their own motion in the base go on; `seat` is the time in which they slide to where the base has them on `to`. |
| `keys` | `t`, `bone`, and at least one of `turn`, `move`, `at`. |
| `reach` | Ends of limbs that go to a place while the bones above bend, see below. |
| `hand` | `t`, `bone`, `shape`, `amount`, `ease`: the fingers below `bone`. The shape is `open`, `fist` (the straightest and the most bent hand of all sequences of the model), `base`, or one moment: `{"sequence": "reload", "frame": 35}`, or `t` in seconds. `amount`, 0 to 1, is how far from the base pose. `only` names the finger bones it is for, with those below them: `fist` for the hand and at the same time `open` for `only` the index is a hand that points. |
| `chain` | Bones in a row that hang and swing, see below. |
| `events` | `t` and one of `sound` (a sound script name), `name` (`muzzle_flash`, `eject_brass` or an `AE_...` name) or `id` (a number); the last two take `options`. Absent: those of the replaced sequence stay. |
| `activity`, `fade_in`, `fade_out` | As in a QC. Absent: as in the replaced sequence, else none, 0.2 and 0.2. |
| `weights` | `{"bone": 0 to 1}`: how much of a bone the game takes from this sequence, for one that plays over others (a player's gesture). A bone not named goes with its parent, a root without one has 0. Absent: as in the replaced sequence, else every bone. Pictures and checks show the whole pose. |

A key:

| Field | Meaning |
|---|---|
| `turn` | `{"axis": "x", "deg": 20}`, or a list done in that order. The axis is `x`, `y`, `z`, one of them with `-`, or `[x, y, z]`. |
| `move` | `[x, y, z]` units along the axes. |
| `at` | A position instead of an amount, in the model unless `in` says otherwise. |
| `point` | What of the bone gets to `at`, in its own axes: the tip of a blade. |
| `through` | Places on the way to `at`, in the same axes: one smooth curve from the key before, at even speed but for `ease`. |
| `in` | Whose axes: `model`, `parent` or a bone. The bone's own when absent. |
| `ease` | How it gets here from the key before: `linear`, `in`, `out`, `inout` (default), `hold` (waits, then jumps), `snap` (fast, slightly too far, back), or a curve `[x1, y1, x2, y2]`: two handles as in CSS, x (0 to 1) is time, y (-3 to 4) the way. The same in a reach and a hand shape. |

Amounts count from the pose the bone would have without keys, not from the
key before: to stay somewhere, repeat the key. A bone starts without any
offset unless it has a key at 0. Turns and moves of a bone go their own ways.

A reach. With only `bone` that bone stays where it is in the model while the
rest moves (a planted foot); with `to` it stays on that (a hand on a gun):

| Field | Meaning |
|---|---|
| `bone` | The end: a hand, a foot. The two bones above it bend, bones that share the turn of the forearm go along. |
| `root` | Bends more: from this bone on. |
| `to` | The bone or attachment that carries the place, or `model` (default). |
| `at` | The place, in the axes of `to`. |
| `like` | Instead: the place and direction it has on `to` in `{"sequence", "frame"}` (or `"t"`), or where it was at `{"t": 0.5}` of this animation. |
| `move`, `turn` | On from there, or from where it is, in the axes of `to`. |
| `face` | How it is turned: `[{"axis": "x", "to": "-y"}, {"axis": "-y", "to": "z"}]`, this axis of the bone goes that way in the axes of `to`. The first is exact, the second as near as can be. `turn` goes on from there. The rig tells the `fingers` and `palm` of a hand in its own axes. |
| `point`, `through` | As for a key. |
| `roll` | Degrees the elbow or knee turns around the line from the first bone to the end. |
| `from`, `blend`, `ease` | It is there at `from` (default 0) and sets out `blend` seconds before (0.15), but not before the last goal was reached. |
| `till` | Lets go, and is back in its own pose `blend` later. Until the next reach of this bone when absent. |

A hand takes something: it reaches for it with `till` at the time a `follow`
gives it to the hand, and the next `reach` carries both on. Without `till` the
hand would hang on what hangs on it, which is an error. Bones never get
longer: an end that cannot get to its goal stays short of it, and a warning
says when and by how much.

A chain: a rope, a cable, a tail, a strap. Its bones keep their lengths and
turn along the row, and do not fold back on each other: 120 degrees from one
to the next is the most, or what they have in their own pose.

| Field | Meaning |
|---|---|
| `bones`, or `from` and `to` | The row, in order; or its ends when each is the parent of the next. |
| `pins` | What does not hang free: `bone`; `to` (a bone or `model`) and `at` in its axes, or without `at` where it is when taken; without `to` its own pose and keys, along with which it is taken. `from`, `till`; `blend` (0.1): seconds to come to `at`. Absent: the first bone in its own pose. |
| `gravity` | 1 is the game's (600 units/s²). Default 1, or 0 with a `stiffness`. |
| `stiffness` | 0, a rope, to 1, a rod: springs back to its own pose, the tip last. That makes a tail lag behind the body. |
| `damping` | 0 to 1, default 0.1: how soon it comes to rest. |
| `floor` | Height in the model it lies on. |
| `start` | `rest` (default): it has hung there for a while. One that nothing holds at 0 s, no pin, `stiffness` or `floor`, falls from its own pose. `base`: falls from its own pose. |

Hand over hand is a pin per grip with `from` and `till`. Either a hand holds
the rope (a pin `to` the hand) or it goes along with it (a `reach` to a bone
of the rope); both for one hand are an error. Pins further apart or
closer than the bones between allow change their lengths, with a warning. Nothing collides but the floor.

A rope and the body that pulls it are two models in the game, and two models
cannot share a sequence. Make two with the same `seconds` and `fps`: in the
one of the body the hands `reach` places in the `model`; in the one of the
rope the same places, at the same times, are pins or keys of its bones. Both
props then stand in the same place and play at the same moment.

## Motion files

`"base": { "bvh": "wave.bvh", "from": 0.5, "till": 3 }` puts a BVH file on a
body: motion capture, or what a text-to-motion model wrote. This crate has no
disk: `Bvh::parse` the file and put it in `spec.base.clip`.

| Field | Meaning |
|---|---|
| `bvh` | The path. `prybar` takes a relative one from the folder of the spec. |
| `from`, `till` | Seconds of the file; all of it when absent, at most 60. |
| `map` | `{"joint": "bone"}` where names do not tell; `null` for a joint to leave out. |
| `in_place` | Takes the way over the ground off at one even speed. |
| `speed`, `fit` | As for a sequence. |

- Joints are found from the ends of the limbs upward, for `LeftLeg` is a thigh
  to some and a shin to others. Known to need no `map`: SprongMotion (22
  joints), Kimodo SOMA (30 and 77 joints, with either rest pose).
- What a joint turns away from its rest, the bone turns away from the bind
  pose. Arms and legs are first turned to where the file has them at rest. A
  rest nobody can stand in is set right, or refused with what to do.
- A back or neck with more or fewer joints is spread evenly.
- It starts in the middle of the model, to its front. Feet are where the file
  has them, in the size of these legs; while one stands flat it is held in
  place (not when it glides on for more than 15 % of the leg), and the hips give way
  by up to 3 % so straight legs reach.
- Bones that share the turn of a hand get their part of it, unless `map` gives
  them a joint. Fingers and all
  that no joint moves stay as in the bind pose on the bone above.
- 30 frames a second at most unless `fps` says more.

`Baked::source` tells which joint moves which bone, what is `still` and
`unused`, and how far (`travel`) and fast (`speed`) the body goes. In the game a
sequence does not move the entity: with `in_place` that is the speed to move
it at.

The files of SprongMotion hold no roll of the arms, only where they point, so
palms may face the wrong way: `reach` or a `turn` key sets them.

## Order

For each bone, after those it depends on: its base pose on its parent, or
what it follows; then its keys on top. So keys on a slide work while it
follows a gun that turns. Finger shapes change the base pose, so keys on a
finger add to them. A limb is placed by its keys first and then bends, after
what it reaches for; that decides which way an elbow goes. Two bones that depend on each other are an error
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
| `bent_wrist` | a hand is twisted from its usual turn and bent, together past what a wrist can (90 degrees of the one or 70 of the other, as sides of a square), for 0.4 s and 1.5 times longer than in any of 3 or more sequences |
| `even_speed` | something turns 400 degrees in 0.3 s or more with no frame under 80 % of its top speed, or 170 degrees in 0.35 s with none under 92 %. Not in a loop, not for what falls |
| `frozen` | nothing moves (made clips only) |
| `out_of_view` | what a view model holds leaves the picture and stays out for 0.3 s |
| `crossing` | a finger joint is 0.6 units deeper in the box around a held part than in any sequence |

They were set on the sequences of real models: of the 377 of one character that
are no layers 21 have a finding (poses put in a row, falls and throws, feet
that do slide, a hand that ends elsewhere); of the 7 of a pistol 2, for a slide
and a hammer that end where they did not start.

`bent_wrist` and `even_speed` were set on 1290 sequences of 53 models: 4 and 4
have one (a body that spins as it dies, two reloads that work with a wrung
wrist). There is no check for parts that all start and stop together: in 19 of
25 stock reloads both hands do start within a frame.

## New bones

`bones::add` appends bones, so all that counts bones stays right. Vertices in
the same place are one (a texture seam does not split a piece); pieces come from
the first level of detail, vertices only others draw go with the nearest. A new
bone is turned like the model. Its place on its parent comes from the parent's
stored inverse bind, not from the bind pose, so every frame there is looks the
same, also where the two disagree. A row blends two bones around each joint.
Convex parts of a single solid that lie in the box of what a bone moves (one unit
of slack) become a solid of that bone.

## Limits

60 s, 120 fps, 4096 frames, 128 bones, 1000 keys, 256 follows, 256 names,
1000 reaches, 256 hand shapes, 512 joints in a BVH file, 64 places in a `through`,
64 chains of 64 bones and 64 pins, 16 MiB.
Frames are computed in double precision without the C library's trigonometry
and rounded to six digits, so they are the same on every system.
