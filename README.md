# Arbor

A procedural botanical simulator using Lindenmayer systems (L-systems).

## What are L-Systems?

L-systems were invented by Hungarian biologist Aristid Lindenmayer in 1968 to model plant growth. The core insight is remarkable: complex organic structures can emerge from simple string-rewriting rules applied repeatedly.

### The Basic Idea

1. **Axiom**: Start with a string (e.g., `X`)
2. **Rules**: Define how characters transform (e.g., `X → F[+X][-X]`)
3. **Iterate**: Apply rules repeatedly to grow the string
4. **Interpret**: Read the final string as drawing commands

### Turtle Graphics

The generated string is interpreted as commands for a "turtle" that draws as it moves:

| Symbol | Meaning |
|--------|---------|
| `F` | Move forward, drawing a line |
| `f` | Move forward without drawing |
| `+` | Turn right by the angle |
| `-` | Turn left by the angle |
| `[` | Save position and angle (push to stack) |
| `]` | Restore saved position and angle (pop from stack) |
| `|` | Turn around (180°) |
| `X, Y, A, B` | Variables (replaced by rules, not drawn) |

### A Simple Example: Binary Tree

```
Axiom: X
Rules: X → F[+X][-X]
       F → FF
Angle: 45°
```

**Iteration 0:** `X`
**Iteration 1:** `F[+X][-X]`
**Iteration 2:** `FF[+F[+X][-X]][-F[+X][-X]]`

The `[` and `]` create branching - the turtle saves its state, draws a branch, then returns to draw another branch in a different direction.

## Installation

```bash
cd arbor
cargo build --release
```

## Usage

### Generate a Preset

```bash
# Basic usage
./target/release/arbor grow fern

# With options
./target/release/arbor grow oak -i 6 -s 42 -o my_oak.png --width 1200 --height 1200

# With ASCII preview
./target/release/arbor grow binary-tree -i 6 --ascii
```

### Create Growth Animation

```bash
./target/release/arbor animate fern -i 5 -o fern_growth.gif --delay 80
```

### Define Custom L-Systems

```bash
# Simple branching
./target/release/arbor custom --axiom "X" --rules "X=F[+X][-X],F=FF" --angle 45 -i 6

# Bush-like structure
./target/release/arbor custom --axiom "F" --rules "F=FF+[+F-F-F]-[-F+F+F]" --angle 22.5 -i 4
```

### Generate Random Species

```bash
./target/release/arbor species -s 42 -i 6 -o mystery_plant.png
```

### List All Presets

```bash
./target/release/arbor list
```

## Available Presets

### Botanical

| Preset | Description | Suggested Iterations |
|--------|-------------|---------------------|
| `binary-tree` | Symmetric branching tree | 6-8 |
| `stochastic-tree` | Random variations in branching | 5-7 |
| `pine` | Tall coniferous tree | 5-6 |
| `willow` | Weeping willow with drooping branches | 4-5 |
| `oak` | Sturdy tree with irregular branching | 5-6 |
| `bonsai` | Miniature sculpted tree | 6-7 |
| `fern` | Classic fern frond | 5-6 |
| `barnsley-fern` | Barnsley's famous fern fractal | 5-6 |
| `bush` | Dense shrub | 4-5 |
| `flower-bush` | Flowering ornamental (pink) | 5-6 |
| `seaweed` | Underwater kelp | 4-5 |
| `coral` | Branching coral reef | 4-5 |
| `grass` | Tuft of grass blades | 5-6 |
| `vine` | Climbing vine with tendrils | 5-6 |

### Mathematical Fractals

| Preset | Description | Suggested Iterations |
|--------|-------------|---------------------|
| `dragon` | Dragon curve | 10-14 |
| `koch` | Koch snowflake | 4-5 |
| `sierpinski` | Sierpinski triangle | 6-8 |
| `hilbert` | Hilbert space-filling curve | 5-6 |
| `penrose` | Penrose tiling element | 4-5 |
| `spiral` | Phyllotactic spiral (golden angle) | 5-6 |

## Understanding the Presets

### Fern (Classic L-System)

```
Axiom: X
Rules: X → F+[[X]-X]-F[-FX]+X
       F → FF
Angle: 25°
```

This creates the characteristic fern shape where each frond contains smaller versions of itself - true fractal self-similarity.

### Dragon Curve

```
Axiom: FX
Rules: X → X+YF+
       Y → -FX-Y
Angle: 90°
```

A space-filling curve that never crosses itself. At high iterations, it tiles the plane with a dragon-like shape.

### Koch Snowflake

```
Axiom: F++F++F
Rules: F → F-F++F-F
Angle: 60°
```

Starting from a triangle, each straight edge is replaced with a "bump", creating the famous snowflake with infinite perimeter but finite area.

## Stochastic L-Systems

Some presets use **stochastic rules** where a symbol can be replaced by different strings with certain probabilities. This creates natural variation:

```
Oak tree rules:
  X → F[+FX][-FX]FX  (33% chance)
  X → F[-FX]FX       (33% chance)
  X → F[+FX]FX       (34% chance)
```

Each generation produces a unique tree, but they all share the "oak-like" character.

## Tips for Creating Custom L-Systems

### Angle Selection

- **15-25°**: Natural-looking plants
- **30-45°**: More geometric trees
- **60°**: Hexagonal patterns (Koch)
- **90°**: Square patterns (Dragon, Hilbert)
- **120°**: Triangular patterns (Sierpinski)
- **137.5°**: Golden angle (phyllotaxis, sunflowers)

### Rule Design Patterns

**Simple branching:**
```
X → F[+X][-X]
```

**Alternating branches:**
```
X → F[+X]F[-X]+X
```

**Dense foliage:**
```
F → FF+[+F-F-F]-[-F+F+F]
```

**Asymmetric growth:**
```
X → F[-X]F[+X]X
```

### Iteration Count

More iterations = more detail but exponentially longer strings:

| Iterations | Typical String Length | Segments |
|------------|----------------------|----------|
| 3 | ~100 | ~30 |
| 5 | ~1,000 | ~300 |
| 7 | ~10,000 | ~3,000 |
| 10 | ~100,000+ | ~30,000+ |

## The Mathematics Behind It

L-systems are a type of **formal grammar** - specifically, they're **context-free** grammars where every symbol is rewritten in parallel at each step (unlike sequential parsing).

The **self-similarity** in L-system plants mirrors real biology: a branch looks like a smaller tree, a fern frond looks like a smaller fern. This **recursive structure** is encoded directly in the rules.

The connection to **fractals** is deep: many L-systems generate structures with non-integer Hausdorff dimensions. The Koch snowflake, for instance, has dimension log(4)/log(3) ≈ 1.26.

## Examples Gallery

```bash
# Delicate fern
./target/release/arbor grow fern -i 6 -o fern.png

# Ancient oak
./target/release/arbor grow oak -i 6 -s 777 -o oak.png

# Mathematical dragon
./target/release/arbor grow dragon -i 12 -o dragon.png

# Watch a tree grow
./target/release/arbor animate binary-tree -i 8 -o tree_growth.gif

# Discover a new species
./target/release/arbor species -s 12345 -i 6 -o discovery.png
```

## Further Reading

- Lindenmayer, A. & Prusinkiewicz, P. (1990). *The Algorithmic Beauty of Plants*
- The classic text, freely available online
- Covers everything from basic L-systems to advanced botanical modeling

## License

Public domain. Grow freely.
