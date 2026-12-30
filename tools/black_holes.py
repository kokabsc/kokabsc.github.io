"""Renders the black holes in static/black-holes/. Needs numpy and Pillow:
python3 tools/black_holes.py, or with the names of the pictures to render.

Light is traced backwards from the viewer through the curved space around a non-rotating
black hole, onto a thin disc of gas that orbits it. The bent light shows the far side of
the disc above and below the shadow; the side moving toward the viewer is brighter.
Lengths are in Schwarzschild radii.
"""

import os
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image

SIDE = 1200  # a multiple of 40
SUPERSAMPLING = 2
HALF_WIDTH = 14.0  # from the middle of a picture to its border
INNER, OUTER = 3.0, 9.6  # edges of the disc; the inner one is the last stable orbit
FAR = 24.0
SHADOW = np.array([0.012, 0.016, 0.03], np.float32)
OUT = Path(__file__).parent.parent / "static" / "black-holes"

ORANGE = ["#6e1f02", "#c94a06", "#fd7014", "#ffab58", "#fff0d8"]
AMBER = ["#7d3c02", "#d17a08", "#ffae24", "#ffd374", "#fffae8"]

# Colors from the coolest to the hottest gas, inclination of the disc (90 is edge-on) and
# rotation of the picture, both in degrees, and a seed for the texture.
PICTURES = {
    "home": (ORANGE, 80, -14, 3),
    "companion": (AMBER, 77, -14, 8),
}


def rgb(color):
    return np.array([int(color[i : i + 2], 16) for i in (1, 3, 5)], np.float32) / 255


def smoothstep(low, high, x):
    t = np.clip((x - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


class Noise:
    """Three-dimensional gradient noise, between about -1 and 1."""

    def __init__(self, seed):
        random = np.random.default_rng(seed)
        self.table = random.permutation(256).astype(np.int32)
        gradients = random.normal(size=(256, 3)).astype(np.float32)
        self.gradients = gradients / np.linalg.norm(gradients, axis=1, keepdims=True)

    def __call__(self, x, y, z):
        cells = [np.floor(axis).astype(np.int32) for axis in (x, y, z)]
        fx, fy, fz = (axis - cell for axis, cell in zip((x, y, z), cells))
        u, v, w = (f * f * f * (f * (f * 6 - 15) + 10) for f in (fx, fy, fz))
        total = 0
        for i in (0, 1):
            for j in (0, 1):
                for k in (0, 1):
                    index = self.table[(cells[0] + i) & 255]
                    index = self.table[(index + cells[1] + j) & 255]
                    index = self.table[(index + cells[2] + k) & 255]
                    g = self.gradients[index]
                    dot = g[..., 0] * (fx - i) + g[..., 1] * (fy - j) + g[..., 2] * (fz - k)
                    weight = (u if i else 1 - u) * (v if j else 1 - v) * (w if k else 1 - w)
                    total = total + weight * dot
        return total * 1.6


def gas(noise, colors, radius, angle, shift):
    """Color and opacity of the disc. `shift` is the change in the light's frequency."""
    # Inner gas orbits faster, which winds everything into tight spirals.
    wound = angle + 5.5 * np.log(radius)
    c, s = np.cos(wound), np.sin(wound)
    clouds = noise(1.1 * radius, 1.8 * c, 1.8 * s) + 0.5 * noise(2.6 * radius, 3.5 * c, 3.5 * s)
    strands = noise(6 * radius, 2.2 * c, 2.2 * s) + 0.6 * noise(15 * radius, 3 * c, 3 * s + 9)
    texture = 1 + 0.42 * clouds + 0.38 * strands

    edges = smoothstep(INNER - 0.15, INNER + 0.5, radius) * (1 - smoothstep(4.5, OUTER, radius))
    heat = 0.92 * (INNER / radius) ** 0.8 * texture**0.7 * shift**1.6
    stops = np.linspace(0.08, 0.98, len(colors))
    ramp = np.stack([rgb(color) for color in colors])
    color = np.stack([np.interp(heat, stops, ramp[:, i]) for i in range(3)], -1)
    opacity = np.clip(edges * (0.25 + 0.85 * heat) * np.clip(texture, 0.1, 1.5), 0, 1)
    return color.astype(np.float32), opacity.astype(np.float32)


def strip(name, first, rows):
    """Some rows of a picture: premultiplied light and its opacity, and the shadow."""
    colors, inclination, rotation, seed = PICTURES[name]
    noise, side = Noise(seed), SIDE * SUPERSAMPLING
    axis = ((np.arange(side, dtype=np.float32) + 0.5) / side - 0.5) * 2 * HALF_WIDTH
    px, py = np.meshgrid(axis, -axis[first : first + rows])
    turn = np.radians(rotation)
    x = (np.cos(turn) * px - np.sin(turn) * py).ravel()
    y = (np.sin(turn) * px + np.cos(turn) * py).ravel()
    light = np.zeros((x.size, 3), np.float32)
    alpha = np.zeros(x.size, np.float32)
    shadow = np.zeros(x.size, np.float32)

    tilt = np.radians(inclination)
    normal = np.array([0, np.sin(tilt), np.cos(tilt)], np.float32)
    across = np.array([1, 0, 0], np.float32)
    along = np.cross(normal, across)

    # Light passing farther out than this never meets the disc.
    ray = np.flatnonzero(np.hypot(x, y) < OUTER + 1.5)
    position = np.stack([x[ray], y[ray], np.full(ray.size, FAR, np.float32)], -1)
    velocity = np.tile(np.array([0, 0, -1], np.float32), (ray.size, 1))
    momentum = (np.cross(position, velocity) ** 2).sum(-1)
    pull = lambda p, m: (-1.5 * m / (p * p).sum(-1) ** 2.5)[:, None] * p

    while ray.size:
        radius = np.linalg.norm(position, axis=-1)
        step = np.clip(0.055 * radius, 0.03, 1.0)[:, None]
        velocity = velocity + 0.5 * step * pull(position, momentum)
        moved = position + step * velocity
        velocity = velocity + 0.5 * step * pull(moved, momentum)

        before, after = position @ normal, moved @ normal
        hit = np.flatnonzero(before * after < 0)
        if hit.size:
            part = (before[hit] / (before[hit] - after[hit]))[:, None]
            place = position[hit] * (1 - part) + moved[hit] * part
            r = np.linalg.norm(place, axis=-1)
            on = (r > INNER - 0.15) & (r < OUTER)
            hit, place, r = hit[on], place[on], r[on]
            speed = np.sqrt(0.5 / (r - 1))
            motion = np.cross(normal, place) / r[:, None]
            seen = -velocity[hit] / np.linalg.norm(velocity[hit], axis=-1, keepdims=True)
            toward = speed * (motion * seen).sum(-1)
            shift = np.sqrt((1 - speed**2) * (1 - 1 / r)) / (1 - toward)
            color, opacity = gas(
                noise, colors, r, np.arctan2(place @ along, place @ across), shift
            )
            target = ray[hit]
            opacity = opacity * (1 - alpha[target])
            light[target] += color * opacity[:, None]
            alpha[target] += opacity

        position = moved
        radius = np.linalg.norm(position, axis=-1)
        fallen = radius < 1.02
        shadow[ray[fallen]] = 1
        going = ~fallen & ~((radius > OUTER + 2) & ((position * velocity).sum(-1) > 0))
        ray, position, velocity = ray[going], position[going], velocity[going]
        momentum = momentum[going]

    layers = np.concatenate([light, alpha[:, None], shadow[:, None]], -1)
    shape = (rows // SUPERSAMPLING, SUPERSAMPLING, SIDE, SUPERSAMPLING, 5)
    return layers.reshape(shape).mean((1, 3))


def blur(layer, sigma):
    """Done at a quarter of the size, as the result is smooth."""
    small = Image.fromarray(layer.astype(np.float32)).resize((SIDE // 4,) * 2, Image.BOX)
    pixels = np.asarray(small)
    for _ in range(3):  # three box blurs come close to a Gaussian one
        for _ in range(2):
            width = max(1, int(sigma / 4))
            padded = np.pad(pixels, ((width + 1, width), (0, 0)))
            total = padded.cumsum(0, dtype=np.float64)
            pixels = (total[2 * width + 1 :] - total[: -2 * width - 1]).T / (2 * width + 1)
    big = Image.fromarray(pixels.astype(np.float32)).resize((SIDE, SIDE), Image.BICUBIC)
    return np.asarray(big)


def save(name, layers):
    front, shadow = layers[..., :4], layers[..., 4:]
    glow = sum(
        weight * np.stack([blur(front[..., i], sigma * SIDE / 1200) for i in range(4)], -1)
        for weight, sigma in ((0.35, 10), (0.4, 36), (0.75, 95))
    )
    axis = (np.arange(SIDE) + 0.5) / SIDE * 2 - 1
    distance = np.hypot(*np.meshgrid(axis, axis))[..., None]
    glow = np.clip(glow, 0, None) * (1 - smoothstep(0.45, 0.98, distance))
    # Only as opaque as it is bright, so that it never darkens a dark page.
    glow = 1.25 * np.concatenate([glow[..., :3], glow[..., :3].max(-1, keepdims=True)], -1)
    # From back to front: glow, shadow, a little glow in front of the shadow, the disc.
    behind = glow * (1 - shadow) + np.concatenate([SHADOW, [1]]) * shadow
    behind[..., :3] += 0.3 * glow[..., :3] * shadow
    picture = front + behind * (1 - front[..., 3:])
    alpha = np.clip(picture[..., 3:], 0, 1)
    color = picture[..., :3] / np.maximum(picture[..., 3:], 1e-4)
    # The lossy format mixes neighboring colors, also those of transparent pixels.
    color = np.where(alpha < 0.004, front[..., :3].sum((0, 1)) / front[..., 3].sum(), color)
    # Grain of less than one step, so that the glow has no visible bands.
    grain = np.random.default_rng(0).uniform(-0.5, 0.5, alpha.shape) / 255
    pixels = np.concatenate([color, alpha + grain * (alpha > 0)], -1)
    pixels = (np.clip(pixels, 0, 1) * 255 + 0.5).astype(np.uint8)
    Image.fromarray(pixels).save(OUT / f"{name}.webp", quality=88)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    rows = 40 * SUPERSAMPLING
    firsts = range(0, SIDE * SUPERSAMPLING, rows)
    with Pool(min(8, os.cpu_count())) as pool:
        for name in sys.argv[1:] or PICTURES:
            strips = pool.starmap(strip, [(name, first, rows) for first in firsts], 1)
            save(name, np.concatenate(strips))
