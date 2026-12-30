"""Renders the pictures of the research page in static/research/. Needs numpy and Pillow:
python3 tools/research_pictures.py, or with the names of the pictures to render.

Each picture is computed from a simple model of its subject. They are illustrations: no
picture shows real data or a result.
"""

import os
import sys
from multiprocessing import Pool
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from black_holes import rgb, smoothstep

OUT = Path(__file__).parent.parent / "static" / "research"
NIGHT = rgb("#181214")
# From faint to bright.
COLORS = ["#3a1a22", "#8c2233", "#e0242f", "#fd7014", "#ffb52e", "#fff3dc"]


def ramp(value, colors=COLORS):
    stops = np.linspace(0, 1, len(colors))
    table = np.stack([rgb(color) for color in colors])
    return np.stack([np.interp(value, stops, table[:, i]) for i in range(3)], -1)


def splat(canvas, x, y, light):
    """Adds the light of points at pixels x, y, shared between the four nearest pixels."""
    height, width, _ = canvas.shape
    left, top = np.floor(x).astype(int), np.floor(y).astype(int)
    for i in (0, 1):
        for j in (0, 1):
            weight = np.abs(1 - i - (x - left)) * np.abs(1 - j - (y - top))
            on = (left + i >= 0) & (left + i < width) & (top + j >= 0) & (top + j < height)
            index = (top[on] + j) * width + left[on] + i
            for channel in range(3):
                canvas[..., channel] += np.bincount(
                    index, weight[on] * light[on, channel], width * height
                ).reshape(height, width)


def blur(canvas, sigma):
    rows, columns, _ = canvas.shape
    # Dark borders, or the light would come in again on the opposite side.
    border = int(3 * sigma)
    canvas = np.pad(canvas, ((0, border), (0, border), (0, 0)))
    height, width, _ = canvas.shape
    fy, fx = np.fft.fftfreq(height)[:, None], np.fft.rfftfreq(width)[None]
    window = np.exp(-2 * (np.pi * sigma) ** 2 * (fx**2 + fy**2))[..., None]
    light = np.fft.irfft2(np.fft.rfft2(canvas, axes=(0, 1)) * window, (height, width), (0, 1))
    return np.clip(light[:rows, :columns], 0, None)


def develop(canvas, exposure=1.0):
    """Light to colors, without clipping the brightest parts."""
    return NIGHT + (1 - NIGHT) * (1 - np.exp(-exposure * canvas))


def population():
    """Mass spectra, a line for each redshift: a falling power law with two peaks."""
    scale, width, height, lines = 2, 1600, 900, 64
    random = np.random.default_rng(4)
    picture = Image.new("RGB", (width * scale, height * scale), tuple((NIGHT * 255).astype(int)))
    draw = ImageDraw.Draw(picture)
    x = np.linspace(-1.25, 1.25, 1100)
    mass = np.interp(x, [-1, 1], [0, 1])
    for depth in np.linspace(1, 0, lines):  # 1 is the farthest
        near = 1 / (1 + 1.5 * depth)
        first, second = 0.24 + 0.05 * depth, 0.66 - 0.12 * depth
        rate = np.exp(-(((depth - 0.42) / 0.3) ** 2))
        density = (0.25 + 0.75 * rate) * np.exp(-(((mass - first) / 0.055) ** 2))
        density += 0.72 * np.exp(-(((depth - 0.5) / 0.28) ** 2)) * np.exp(
            -(((mass - second) / 0.085) ** 2)
        )
        density += 0.2 * np.exp(-2.5 * np.clip(mass - first, 0, None)) * smoothstep(0.1, 0.3, mass)
        wiggle = sum(
            random.normal() * np.sin(k * 7 * mass + random.uniform(0, 7)) / k for k in range(2, 9)
        )
        density = density * (1 + 0.07 * wiggle) + 0.008 * np.abs(wiggle)
        px = (0.5 + 0.62 * near * x * 1.25) * width * scale
        py = (0.27 + 0.78 * (near - 0.4) / 0.6 - 0.62 * near * density) * height * scale
        points = list(zip(px, py))
        draw.polygon([*points, (px[-1], 9999), (px[0], 9999)], fill=tuple((NIGHT * 255).astype(int)))
        fade = 0.35 + 0.65 * near
        color = ramp(np.clip(0.2 + 0.95 * density, 0, 1)) * fade * 255
        for a, b, c in zip(points, points[1:], color.astype(int)):
            draw.line([a, b], fill=tuple(c), width=round(1.2 * scale + 2.2 * scale * near**2))
    sharp = np.asarray(picture.resize((width, height), Image.LANCZOS), float) / 255
    glow = np.clip(sharp - NIGHT, 0, None)
    return sharp + 0.7 * blur(glow, 9) + 0.8 * blur(glow, 40)


def binary():
    """The gravitational waves of two bodies in orbit, as ripples of a sheet."""
    width, height = 1200, 1500
    canvas = np.zeros((height, width, 3))
    random = np.random.default_rng(1)
    for _ in range(12):
        count = 1_000_000
        radius = 13 * np.sqrt(random.random(count))
        angle = 2 * np.pi * random.random(count)
        # Many of the points lie on rings, which draw lines on the sheet.
        ring = random.random(count) < 0.45
        radius[ring] = np.round(radius[ring] * 9) / 9
        phase = 2 * angle + 2.6 * radius + 1.4 * np.log(radius + 0.2)
        size = 0.85 * smoothstep(0.1, 1.6, radius) / (0.75 + 0.3 * radius) ** 0.8
        lift = size * np.cos(phase)
        slope = -np.sin(phase)
        x, y = radius * np.cos(angle), radius * np.sin(angle)
        tilt = np.radians(52)
        away = 15 + y * np.sin(tilt) - lift * np.cos(tilt)
        px = width * (0.5 + 1.5 * x / away)
        py = height * 0.40 - width * 1.5 * (y * np.cos(tilt) + lift * np.sin(tilt)) / away
        heat = np.clip(0.36 + 0.3 * np.cos(phase) + 0.75 * np.exp(-radius / 1.8), 0, 1)
        warm = np.clip(1.25 * np.exp(-radius / 3.6), 0, 1)[:, None]
        color = (1 - warm) * ramp(heat, COLORS[:3]) + warm * ramp(heat, ["#c23c0a", "#fd7014", "#ffa03a"])
        bright = (0.12 + np.clip(0.5 + 0.5 * slope, 0, 1) ** 2.5)
        bright *= 1 - smoothstep(8, 13, radius)
        splat(canvas, px, py, color * bright[:, None] * 0.16)
    return develop(canvas + 0.35 * blur(canvas, 8) + 0.35 * blur(canvas, 45), 1.1)


def posterior():
    """Many chains at once, which wind from everywhere into the peaks of a distribution."""
    width, height, chains = 1600, 900, 9000
    random = np.random.default_rng(12)
    peaks = np.array([[-1.55, 0.5], [0.3, 0.85], [1.75, 0.1]])
    sizes, weights = np.array([0.6, 0.45, 0.6]), np.array([1.0, 0.8, 1.0])
    turns = np.array([1.0, -1.0, 1.0])  # neighbors wind in opposite directions
    place = np.stack([random.uniform(-3.4, 3.4, chains), random.uniform(-2, 2, chains)], -1)
    canvas = np.zeros((height, width, 3))
    steps = 900
    for step in range(steps):
        apart = peaks - place[:, None]
        share = weights * np.exp(-(apart**2).sum(-1) / (2 * sizes**2)) + 1e-12
        share /= share.sum(-1, keepdims=True)
        pull = (share[..., None] * apart).sum(1)
        across = ((share * turns)[..., None] * apart).sum(1)
        turned = np.stack([-across[:, 1], across[:, 0]], -1)
        x, y = place.T
        drift = np.stack([np.sin(1.9 * y + 0.6 * x), np.cos(1.7 * x - 0.8 * y)], -1)
        move = pull + 1.5 * turned + 0.35 * drift * np.clip((pull**2).sum(-1), 0, 1)[:, None]
        speed = np.linalg.norm(move, axis=-1, keepdims=True)
        place = place + 0.0055 * move / (0.35 + speed)
        close = np.exp(-speed[:, 0] / 0.32)
        light = ramp(np.clip(0.18 + 0.85 * close, 0, 1)) * (0.034 + 0.012 * close)[:, None]
        light *= smoothstep(0, 0.12, step / steps)
        splat(canvas, width / 2 + 262 * place[:, 0], height / 2 - 262 * place[:, 1], light)
    return develop(canvas + 0.3 * blur(canvas, 7) + 0.3 * blur(canvas, 40), 1.5)


def samples():
    """The grid of a simple distribution, bent by smooth maps into a complicated one."""
    width, height = 1300, 1000
    canvas = np.zeros((height, width, 3))
    random = np.random.default_rng(7)
    for _ in range(12):
        u, v = random.uniform(-2.7, 2.7, (2, 1_000_000))
        kind = random.random(u.size)
        u = np.where(kind < 0.45, np.round(u * 13) / 13, u)
        v = np.where(kind > 0.55, np.round(v * 13) / 13, v)
        x = u + 0.55 * np.sin(1.35 * v + 0.4)
        y = v + 0.62 * np.sin(1.25 * x + 0.9)
        x = x + 0.42 * np.sin(1.7 * y + 2.2)
        x, y = 0.95 * x + 0.3 * y, -0.42 * x + 0.62 * y
        near = np.exp(-(u**2 + v**2) / 2.6)
        light = ramp(np.clip(0.2 + 0.72 * near, 0, 1)) * (0.02 + 0.2 * near)[:, None]
        splat(canvas, width * (0.52 + 0.17 * x), height * (0.4 - 0.2 * y), light)
    return develop(canvas + 0.3 * blur(canvas, 6) + 0.25 * blur(canvas, 40), 1.1)


def spectrogram():
    """The power over time and frequency of an inspiral signal hidden in noise."""
    width, height, rate, seconds = 1600, 900, 4096, 2.5
    random = np.random.default_rng(21)
    time = np.arange(int(rate * seconds)) / rate
    left = np.clip(1.62 - time, 0, None)
    pitch = np.minimum(27 * (left + 1e-5) ** (-3 / 8), 330)
    phase = 2 * np.pi * np.cumsum(pitch) / rate
    fade = np.where(time < 1.62, 1, np.exp(-(time - 1.62) / 0.012))
    signal = 0.42 * (pitch / 40) ** (2 / 3) * np.sin(phase) * fade * smoothstep(0, 0.5, time)
    spectrum = np.fft.fft(signal + 0.75 * random.normal(size=time.size))
    pitches = np.fft.fftfreq(time.size, 1 / rate)
    rows = np.geomspace(520, 2.5, 300)
    columns = np.linspace(0.12, 2.2, 800)
    power = []
    for center in rows:
        window = np.exp(-(((pitches - center) / (center / 7)) ** 2)) / np.sqrt(center)
        wave = np.abs(np.fft.ifft(spectrum * window * (pitches > 0))) ** 2
        power.append(np.interp(columns, time, wave))
    power = np.array(power)
    power = np.sqrt(power / np.quantile(power, 0.9985))
    image = Image.fromarray(power.astype(np.float32)).resize((width, height), Image.BICUBIC)
    heat = np.clip(np.asarray(image), 0, 1)
    light = ramp(heat, ["#181214", "#4a1a26", "#b3222f", "#fd7014", "#ffb52e", "#fff3dc"])
    glow = np.clip(light - 0.45, 0, None)
    return light + 0.5 * blur(glow, 14) + 0.9 * blur(glow, 50)


PICTURES = {f.__name__: f for f in (population, binary, posterior, samples, spectrogram)}


def render(name):
    pixels = PICTURES[name]()
    # Grain of less than one step, so that smooth parts have no visible bands.
    grain = np.random.default_rng(0).uniform(-0.5, 0.5, (*pixels.shape[:2], 1)) / 255
    pixels = (np.clip(pixels + grain, 0, 1) * 255 + 0.5).astype(np.uint8)
    Image.fromarray(pixels).save(OUT / f"{name}.webp", quality=84)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    with Pool(min(5, os.cpu_count())) as pool:
        pool.map(render, sys.argv[1:] or PICTURES, 1)
