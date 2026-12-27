#!/usr/bin/env python3
"""Generate the 16x16 block textures for the corpse model (pixel art, deterministic)."""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/corpse/textures/block"
OUT.mkdir(parents=True, exist_ok=True)


def hex_rgb(value):
    value = value.lstrip("#")
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4))


def make(name, paint):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 255))
    px = img.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = paint(x, y) + (255,)
    img.save(OUT / name)


def face(x, y):
    skin = hex_rgb("d8a77b")
    skin_light = hex_rgb("e6b88d")
    skin_shade = hex_rgb("bf8a62")
    hair = hex_rgb("3b2a22")
    hair_dark = hex_rgb("2b1d18")
    eye = hex_rgb("1e1a18")
    mouth = hex_rgb("7a4a3c")
    # Hair fringe across the forehead and short sideburns.
    if y <= 2 or (y == 3 and (x <= 1 or x >= 14)):
        return hair_dark if (x + y) % 5 == 0 else hair
    # Closed eyes: dark curved lines.
    if y in (6, 7) and ((3 <= x <= 6) or (9 <= x <= 12)):
        if (y == 6 and x in (3, 6, 9,12)) or (y == 7 and 4 <= x <= 5) or (y == 7 and 10 <= x <= 11):
            return eye
        return eye if y == 7 and x in (4, 5, 10, 11) else skin_shade
    # Eyebrows.
    if y == 4 and 3 <= x <= 6 or y == 4 and 9 <= x <= 12:
        return hair_dark
    # Nose shadow.
    if y in (8, 9) and x in (7, 8):
        return skin_shade
    # Mouth.
    if y == 12 and 6 <= x <= 9:
        return mouth
    if y == 13 and x in (7, 8):
        return skin_shade
    # Cheek highlights.
    if y in (9, 10) and x in (2, 13):
        return skin_light
    return skin


def hair(x, y):
    base = hex_rgb("3b2a22")
    dark = hex_rgb("2b1d18")
    light = hex_rgb("50392c")
    if (x * 7 + y * 13) % 11 == 0:
        return light
    if (x * 5 + y * 3) % 7 == 0:
        return dark
    return base


def torso(x, y):
    shirt = hex_rgb("3e6fa8")
    shade = hex_rgb("315787")
    light = hex_rgb("5a8cc4")
    collar = hex_rgb("d8a77b")
    button = hex_rgb("c9d6e8")
    belt = hex_rgb("4a3528")
    buckle = hex_rgb("d9b44a")
    # Collar opening at the top (head side).
    if y <= 2 and 5 <= x <= 10:
        if y == 2 and x in (6, 7, 8, 9):
            return collar
        if y <= 1 and x in (7, 8):
            return collar
    # Center button placket.
    if x in (7, 8) and y >= 4:
        if y in (5, 8, 11) and x == 7:
            return button
        return shade
    # Belt at the leg side (bottom).
    if y >= 13:
        if x in (7, 8) and y >= 14:
            return buckle
        return belt
    # Side shading and folds.
    if x <= 1 or x >= 14:
        return shade
    if (x + y * 2) % 9 == 0 and 2 < y < 13:
        return light
    if (x * 3 + y) % 13 == 0 and 2 < y < 13:
        return shade
    return shirt


def arm(x, y):
    sleeve = hex_rgb("3e6fa8")
    sleeve_shade = hex_rgb("315787")
    cuff = hex_rgb("d5dbe5")
    skin = hex_rgb("d8a77b")
    skin_shade = hex_rgb("bf8a62")
    # Sleeve ends at y=6, cuff at y=7, hand below.
    if y <= 5:
        return sleeve_shade if x <= 1 or x >= 14 else sleeve
    if y == 6:
        return cuff
    if y == 7:
        return sleeve_shade
    if x <= 1 or x >= 14:
        return skin_shade
    if (x + y) % 7 == 0:
        return skin_shade
    return skin


def legs(x, y):
    pants = hex_rgb("39465e")
    shade = hex_rgb("2c374b")
    light = hex_rgb("4a5975")
    shoes = hex_rgb("2a2d33")
    sole = hex_rgb("1d1f23")
    seam = hex_rgb("536480")
    if y >= 13:
        return sole if y == 15 else shoes
    if y == 12:
        return hex_rgb("3a3e45")
    # Seam between the two legs.
    if x in (7, 8):
        return shade
    if (x + y * 2) % 9 == 0:
        return light
    if y % 5 == 0 and x in (3, 12):
        return seam
    if x <= 1 or x >= 14:
        return shade
    return pants


make("corpse_face.png", face)
make("corpse_hair.png", hair)
make("corpse_torso.png", torso)
make("corpse_arm.png", arm)
make("corpse_legs.png", legs)
print("generated:", ", ".join(sorted(p.name for p in OUT.glob("*.png"))))