#!/usr/bin/env python3
"""Generate Sekrets PNG icons using a pure-stdlib anti-aliased SDF rasterizer.

Produces assets/icons/sekrets-64.png, sekrets-256.png, and sekrets-512.png
matching the geometry and palette of assets/icons/sekrets.svg without any
third-party image or SVG dependencies.
"""

from __future__ import annotations

import math
import os
import struct
import zlib
from pathlib import Path

BG_COLOR = (0x14, 0x16, 0x1B)
BORDER_COLOR = (0x2B, 0x31, 0x3C)
ACCENT_COLOR = (0x4F, 0xD6, 0xC0)
SHIELD_TINT_COLOR = (
    round(BG_COLOR[0] * 0.93 + ACCENT_COLOR[0] * 0.07),
    round(BG_COLOR[1] * 0.93 + ACCENT_COLOR[1] * 0.07),
    round(BG_COLOR[2] * 0.93 + ACCENT_COLOR[2] * 0.07),
)


def clamp01(x: float) -> float:
    if x <= 0.0:
        return 0.0
    if x >= 1.0:
        return 1.0
    return x


def smooth_cov(dist: float, aa: float) -> float:
    """Convert signed distance (<=0 inside) into anti-aliased coverage [0, 1]."""
    return clamp01(0.5 - dist / aa)


def lerp_rgb(
    a: tuple[int, int, int], b: tuple[int, int, int], t: float
) -> tuple[float, float, float]:
    return (
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    )


def blend(
    dst_r: float,
    dst_g: float,
    dst_b: float,
    src_r: float,
    src_g: float,
    src_b: float,
    alpha: float,
) -> tuple[float, float, float]:
    inv = 1.0 - alpha
    return (
        dst_r * inv + src_r * alpha,
        dst_g * inv + src_g * alpha,
        dst_b * inv + src_b * alpha,
    )


def sd_round_box(
    px: float, py: float, cx: float, cy: float, half_w: float, half_h: float, radius: float
) -> float:
    qx = abs(px - cx) - (half_w - radius)
    qy = abs(py - cy) - (half_h - radius)
    return math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - radius


def cubic_bezier(
    p0: tuple[float, float],
    p1: tuple[float, float],
    p2: tuple[float, float],
    p3: tuple[float, float],
    steps: int,
) -> list[tuple[float, float]]:
    pts = []
    for i in range(1, steps + 1):
        t = i / steps
        u = 1.0 - t
        x = (
            u * u * u * p0[0]
            + 3.0 * u * u * t * p1[0]
            + 3.0 * u * t * t * p2[0]
            + t * t * t * p3[0]
        )
        y = (
            u * u * u * p0[1]
            + 3.0 * u * u * t * p1[1]
            + 3.0 * u * t * t * p2[1]
            + t * t * t * p3[1]
        )
        pts.append((x, y))
    return pts


def build_shield_polygon() -> list[tuple[float, float]]:
    """Sample the shield path matching assets/icons/sekrets.svg."""
    pts: list[tuple[float, float]] = [
        (256.0, 96.0),
        (374.0, 136.0),
        (374.0, 246.0),
    ]
    pts.extend(
        cubic_bezier((374.0, 246.0), (374.0, 330.0), (320.0, 386.0), (256.0, 416.0), 32)
    )
    pts.extend(
        cubic_bezier((256.0, 416.0), (192.0, 386.0), (138.0, 330.0), (138.0, 246.0), 32)
    )
    pts.append((138.0, 136.0))
    return pts


def build_right_shield_segments() -> list[tuple[float, float, float, float, float]]:
    """Build right-half segments (x0, y0, x1, y1, inv_len2) for symmetric SDF."""
    pts = [
        (256.0, 96.0),
        (374.0, 136.0),
        (374.0, 246.0),
    ]
    pts.extend(
        cubic_bezier((374.0, 246.0), (374.0, 330.0), (320.0, 386.0), (256.0, 416.0), 28)
    )
    segs = []
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        dx = x1 - x0
        dy = y1 - y0
        segs.append((x0, y0, x1, y1, 1.0 / (dx * dx + dy * dy)))
    return segs


SHIELD_POLY = build_shield_polygon()
RIGHT_SHIELD_SEGS = build_right_shield_segments()


def shield_signed_distance(px: float, py: float) -> float:
    """Exact signed distance (negative inside) to the symmetric shield polygon."""
    sx = 256.0 + abs(px - 256.0)
    min_d2 = 1e18
    for x0, y0, x1, y1, inv_len2 in RIGHT_SHIELD_SEGS:
        vx = x1 - x0
        vy = y1 - y0
        wx = sx - x0
        wy = py - y0
        t = clamp01((wx * vx + wy * vy) * inv_len2)
        dx = wx - vx * t
        dy = wy - vy * t
        d2 = dx * dx + dy * dy
        if d2 < min_d2:
            min_d2 = d2

    # Point-in-polygon parity test against the full shield polygon
    inside = False
    n = len(SHIELD_POLY)
    j = n - 1
    for i in range(n):
        xi, yi = SHIELD_POLY[i]
        xj, yj = SHIELD_POLY[j]
        if ((yi > py) != (yj > py)) and (
            px < (xj - xi) * (py - yi) / (yj - yi) + xi
        ):
            inside = not inside
        j = i

    dist = math.sqrt(min_d2)
    return -dist if inside else dist


def keyhole_signed_distance(px: float, py: float) -> float:
    """Signed distance (negative inside) to the keyhole emblem."""
    # Upper circular head at (256, 226), radius 30
    d_circle = math.hypot(px - 256.0, py - 226.0) - 30.0

    # Tapered lower shaft from y=244 (half-width 14) to y=318 (half-width 21), rounded by r=4
    y_top = 244.0
    y_bot = 318.0
    r_round = 4.0
    half_top = 14.0 - r_round
    half_bot = 21.0 - r_round

    dx = abs(px - 256.0)
    if py <= y_top:
        qx = max(dx - half_top, 0.0)
        qy = y_top - py
        d_shaft = math.hypot(qx, qy) - r_round
    elif py >= y_bot:
        qx = max(dx - half_bot, 0.0)
        qy = py - y_bot
        d_shaft = math.hypot(qx, qy) - r_round
    else:
        t = (py - y_top) / (y_bot - y_top)
        half_w = half_top + (half_bot - half_top) * t
        # Normal distance to slanted right edge from (half_top, y_top) to (half_bot, y_bot)
        edge_dx = half_bot - half_top
        edge_dy = y_bot - y_top
        edge_len = math.hypot(edge_dx, edge_dy)
        # Signed distance to infinite line (positive outside)
        nx = edge_dy / edge_len
        ny = -edge_dx / edge_len
        d_edge = (dx - half_top) * nx + (py - y_top) * ny
        # Clamp against top/bottom caps when inside
        d_top = y_top - py
        d_bot = py - y_bot
        d_shaft = max(d_edge, d_top, d_bot) - r_round

    return min(d_circle, d_shaft)


def render_png(size: int, output_path: Path) -> None:
    scale = 512.0 / size
    aa = max(1.15 * scale, 1.0)
    border_half = 4.0
    shield_half_stroke = 12.0

    rows = bytearray()
    for py_i in range(size):
        rows.append(0)  # PNG filter type 0 (None)
        py = (py_i + 0.5) * scale
        in_emblem_y = 72.0 <= py <= 440.0
        in_keyhole_y = 186.0 <= py <= 334.0

        for px_i in range(size):
            px = (px_i + 0.5) * scale
            d_box = sd_round_box(px, py, 256.0, 256.0, 240.0, 240.0, 108.0)
            outer_cov = smooth_cov(d_box, aa)
            if outer_cov <= 0.0:
                rows.extend((0, 0, 0, 0))
                continue

            # Start with dark charcoal background
            r, g, b = float(BG_COLOR[0]), float(BG_COLOR[1]), float(BG_COLOR[2])

            # Subtle border ring along inner boundary of rounded rect (d_box in [-8, 0])
            d_border = abs(d_box + border_half) - border_half
            border_cov = smooth_cov(d_border, aa)
            if border_cov > 0.0:
                r, g, b = blend(
                    r, g, b, BORDER_COLOR[0], BORDER_COLOR[1], BORDER_COLOR[2], border_cov
                )

            if in_emblem_y and 114.0 <= px <= 398.0:
                d_shield = shield_signed_distance(px, py)
                shield_fill_cov = smooth_cov(d_shield, aa)
                if shield_fill_cov > 0.0:
                    r, g, b = blend(
                        r,
                        g,
                        b,
                        SHIELD_TINT_COLOR[0],
                        SHIELD_TINT_COLOR[1],
                        SHIELD_TINT_COLOR[2],
                        shield_fill_cov,
                    )

                d_shield_stroke = abs(d_shield) - shield_half_stroke
                shield_stroke_cov = smooth_cov(d_shield_stroke, aa)
                if shield_stroke_cov > 0.0:
                    r, g, b = blend(
                        r,
                        g,
                        b,
                        ACCENT_COLOR[0],
                        ACCENT_COLOR[1],
                        ACCENT_COLOR[2],
                        shield_stroke_cov,
                    )

                if in_keyhole_y and 216.0 <= px <= 296.0:
                    d_keyhole = keyhole_signed_distance(px, py)
                    key_cov = smooth_cov(d_keyhole, aa)
                    if key_cov > 0.0:
                        r, g, b = blend(
                            r,
                            g,
                            b,
                            ACCENT_COLOR[0],
                            ACCENT_COLOR[1],
                            ACCENT_COLOR[2],
                            key_cov,
                        )

            alpha_byte = round(outer_cov * 255.0)
            rows.extend((round(r), round(g), round(b), alpha_byte))

    def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=9)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"IDAT", idat)
        + png_chunk(b"IEND", b"")
    )
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_bytes(png_bytes)


def main() -> None:
    repo_root = Path(__file__).resolve().parent.parent
    icons_dir = repo_root / "assets" / "icons"
    for size in (64, 256, 512):
        out = icons_dir / f"sekrets-{size}.png"
        render_png(size, out)
        print(f"Generated {out} ({size}x{size})")


if __name__ == "__main__":
    main()
