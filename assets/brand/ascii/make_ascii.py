"""Turn the Open Parakeet mark (and a wordmark set in Outfit) into text art.

Outputs, next to this script:
  logo-ascii.txt     mark, pure ASCII, shape-matched (any terminal, README code blocks)
  logo-blocks.txt    mark, Unicode half blocks; the beak is shaded so it reads apart from the head
  logo-ansi.txt      mark, 24-bit colour half blocks (print it in a terminal: `type`/`cat`)
  banner-ascii.txt   mark over the "Open Parakeet" wordmark, pure ASCII
  banner-blocks.txt  mark over the wordmark, half blocks
  banner-ansi.txt    mark over the wordmark, colour

Usage: python make_ascii.py <colour-mark.png> <Outfit.ttf> [mark-cols]
The colour mark is the green body / yellow beak render on a transparent background.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).parent
MONO = "C:/Windows/Fonts/consola.ttf"
CHARS = " .,:;'`\"^-_~=+*<>!?/\\|()[]{}ilIjJ17rtfLvcxzunoaeswTYVXAUOQCDPbdpqhkFEHKMNWRGBS#%&@$08"
SUB_W, SUB_H = 6, 12  # sub-samples per character cell (cells are about 1:2)
GREEN, YELLOW, INK = (61, 214, 140), (245, 197, 66), (232, 240, 235)


# ------------------------------------------------------------------ raster helpers
def load_mark(path: str) -> tuple[np.ndarray, np.ndarray]:
    """Coverage (0..1) and beak mask, cropped to the ink."""
    a = np.asarray(Image.open(path).convert("RGBA"), dtype=np.float32)
    cov = a[..., 3] / 255.0
    beak = (a[..., 0] > 180) & (a[..., 1] > 140) & (a[..., 2] < 140) & (cov > 0.5)
    box = bbox(cov)
    return cov[box], beak[box]


def bbox(cov: np.ndarray):
    ys, xs = np.where(cov > 0.05)
    if ys.size == 0:
        raise SystemExit("image has no visible ink")
    return slice(ys.min(), ys.max() + 1), slice(xs.min(), xs.max() + 1)


def wordmark(font_path: str, text: str, weight: int = 600) -> np.ndarray:
    font = ImageFont.truetype(font_path, 400)
    try:
        font.set_variation_by_axes([weight])
    except (OSError, AttributeError):
        pass  # not a variable font: use its default weight
    l, t, r, b = font.getbbox(text)
    im = Image.new("L", (r - l + 40, b - t + 40), 0)
    ImageDraw.Draw(im).text((20 - l, 20 - t), text, font=font, fill=255)
    cov = np.asarray(im, dtype=np.float32) / 255.0
    return cov[bbox(cov)]


def resize(arr: np.ndarray, w: int, h: int) -> np.ndarray:
    im = Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8))
    return np.asarray(im.resize((w, h), Image.LANCZOS), dtype=np.float32) / 255.0


def rows_for(arr: np.ndarray, cols: int, px_per_row: float, px_per_col: float) -> int:
    h, w = arr.shape
    return max(1, round(h / w * cols * px_per_col / px_per_row))


# ------------------------------------------------------------------ ASCII (shape-matched)
def glyph_masks() -> tuple[list[str], np.ndarray]:
    font = ImageFont.truetype(MONO, 48)
    w = int(font.getlength("M"))
    asc, desc = font.getmetrics()
    masks = []
    for ch in CHARS:
        im = Image.new("L", (w, asc + desc), 0)
        ImageDraw.Draw(im).text((0, 0), ch, font=font, fill=255)
        masks.append(np.asarray(im.resize((SUB_W, SUB_H), Image.LANCZOS), dtype=np.float32) / 255.0)
    m = np.stack(masks)
    m = m / m.reshape(len(CHARS), -1).max()
    return list(CHARS), np.clip(m, 0, 1).reshape(len(CHARS), -1)


GLYPHS = None


def to_ascii(cov: np.ndarray, cols: int, beak: np.ndarray | None = None) -> list[str]:
    global GLYPHS
    if GLYPHS is None:
        GLYPHS = glyph_masks()
    chars, flat = GLYPHS
    rows = rows_for(cov, cols, SUB_H, SUB_W)
    g = resize(cov, cols * SUB_W, rows * SUB_H)
    bk = resize(beak.astype(np.float32), cols * SUB_W, rows * SUB_H) if beak is not None else None
    out = []
    for r in range(rows):
        line = []
        for c in range(cols):
            ys, xs = slice(r * SUB_H, (r + 1) * SUB_H), slice(c * SUB_W, (c + 1) * SUB_W)
            cell = g[ys, xs].reshape(-1)
            m = cell.mean()
            if m < 0.03:
                line.append(" ")
                continue
            if bk is not None and bk[ys, xs].mean() > 0.5 * m:
                # beak: a lighter texture so it separates from the solid head
                line.append("/" if m < 0.6 else "%")
                continue
            if m > 0.92:
                line.append("@")
                continue
            err = ((flat - cell) ** 2).sum(axis=1) + 2.0 * (flat.mean(axis=1) - m) ** 2 * flat.shape[1]
            line.append(chars[int(err.argmin())])
        out.append("".join(line).rstrip())
    return out


# ------------------------------------------------------------------ half blocks
def half_block_grid(cov, cols, beak=None):
    rows = rows_for(cov, cols, 2, 1)
    on = resize(cov, cols, rows * 2) > 0.45
    bk = resize(beak.astype(np.float32), cols, rows * 2) > 0.5 if beak is not None else np.zeros_like(on)
    return rows, on, bk


def to_blocks(cov, cols, beak=None) -> list[str]:
    rows, on, bk = half_block_grid(cov, cols, beak)
    out = []
    for r in range(rows):
        line = []
        for c in range(cols):
            t, b = on[2 * r, c], on[2 * r + 1, c]
            if (t or b) and (bk[2 * r, c] or bk[2 * r + 1, c]):
                line.append("▓" if t and b else "▒")
            else:
                line.append("█" if t and b else "▀" if t else "▄" if b else " ")
        out.append("".join(line).rstrip())
    return out


def to_ansi(cov, cols, beak=None, color=GREEN) -> list[str]:
    rows, on, bk = half_block_grid(cov, cols, beak)

    def col(r, c):
        if not on[r, c]:
            return None
        return YELLOW if bk[r, c] else color

    out = []
    for r in range(rows):
        line, last = [], None
        width = max((c for c in range(cols) if on[2 * r, c] or on[2 * r + 1, c]), default=-1) + 1
        for c in range(width):
            t, b = col(2 * r, c), col(2 * r + 1, c)
            if t is None and b is None:
                seq, ch = "\x1b[0m", " "
            elif t == b:
                seq, ch = f"\x1b[0;38;2;{t[0]};{t[1]};{t[2]}m", "█"
            elif b is None:
                seq, ch = f"\x1b[0;38;2;{t[0]};{t[1]};{t[2]}m", "▀"
            elif t is None:
                seq, ch = f"\x1b[0;38;2;{b[0]};{b[1]};{b[2]}m", "▄"
            else:
                seq, ch = f"\x1b[0;38;2;{t[0]};{t[1]};{t[2]};48;2;{b[0]};{b[1]};{b[2]}m", "▀"
            if seq != last:
                line.append(seq)
                last = seq
            line.append(ch)
        line.append("\x1b[0m")
        out.append("".join(line))
    return out


def figlet_word() -> list[str] | None:
    """A crisp hand-tuned wordmark (FIGlet "standard") reads better than a tiny raster."""
    try:
        import pyfiglet
    except ImportError:
        return None
    return [l.rstrip() for l in pyfiglet.figlet_format("Open Parakeet", font="standard", width=120).splitlines() if l.strip()]


# ------------------------------------------------------------------ layout
def visible_len(s: str) -> int:
    import re
    return len(re.sub(r"\x1b\[[0-9;]*m", "", s))


def stack(top: list[str], bottom: list[str], gap: int = 1) -> list[str]:
    """Centre `top` over `bottom`."""
    tw = max((visible_len(s) for s in top), default=0)
    bw = max((visible_len(s) for s in bottom), default=0)
    pad = " " * max((bw - tw) // 2, 0)
    return [pad + s if s else s for s in top] + [""] * gap + bottom


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    mark_png, outfit = sys.argv[1], sys.argv[2]
    cols = int(sys.argv[3]) if len(sys.argv) > 3 else 40
    cov, beak = load_mark(mark_png)
    word = wordmark(outfit, "Open Parakeet", weight=700)
    word_cols = 96  # fits a 100-column terminal

    files = {
        "logo-ascii.txt": to_ascii(cov, cols, beak),
        "logo-blocks.txt": to_blocks(cov, cols, beak),
        "logo-ansi.txt": to_ansi(cov, cols, beak),
        "banner-ascii.txt": stack(to_ascii(cov, 26, beak), figlet_word() or to_ascii(word, word_cols)),
        "banner-blocks.txt": stack(to_blocks(cov, 30, beak), to_blocks(word, word_cols)),
        "banner-ansi.txt": stack(to_ansi(cov, 30, beak), to_ansi(word, word_cols, color=INK)),
    }
    for name, lines in files.items():
        (HERE / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"== {name} ({max((visible_len(l) for l in lines), default=0)}x{len(lines)})")
        if "ansi" not in name:
            print("\n".join(lines))


if __name__ == "__main__":
    main()
