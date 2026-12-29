"""The icon of kit: a kit is a baby fox. Draws every size on its own, so that 16 px stays clear: kit.ico."""
from PIL import Image, ImageDraw
import io, struct
LIGHT, DARK, CREAM, SHADE, INK = '#FF8A2A', '#EE6A12', '#FFF1DF', '#F7DCC0', '#2A1A1F'
def fox(px):
    k = 16; s = px * k; im = Image.new('RGBA', (s, s), (0, 0, 0, 0)); d = ImageDraw.Draw(im)
    small = px <= 24
    P = lambda pts, c: d.polygon([(x * s / 64, y * s / 64) for x, y in pts], fill=c)
    M = lambda pts: [(64 - x, y) for x, y in pts]
    O = lambda x, y, r, c: d.ellipse([(x - r) * s / 64, (y - r) * s / 64, (x + r) * s / 64, (y + r) * s / 64], fill=c)
    ear, inner = [(5, 2), (31, 21), (5, 38)], [(10, 11), (22, 21), (10, 30)]
    P(ear, LIGHT); P(M(ear), DARK); P(inner, INK); P(M(inner), INK)
    face = [(32, 17), (18, 19), (3, 37), (32, 63)]
    P(face, LIGHT); P(M(face), DARK)
    cheek = [(3, 37), (17, 41), (28, 50), (32, 63)]
    P(cheek, CREAM); P(M(cheek), SHADE)
    P([(28, 50), (32, 47), (32, 63)], CREAM); P(M([(28, 50), (32, 47), (32, 63)]), SHADE)
    r = 5.0 if small else 4.3
    for x in (20.5, 43.5):
        O(x, 36 if not small else 35, r, INK)
        if not small: O(x + 1.3, 34.4, 1.4, '#FFFFFF')
    n = 5.6 if small else 4.6
    P([(32 - n, 52), (32 + n, 52), (32, 52 + n * 1.35)], INK)
    return im.resize((px, px), Image.LANCZOS)
SIZES = [16, 20, 24, 32, 40, 48, 64, 256]
def png(im): b = io.BytesIO(); im.save(b, 'PNG'); return b.getvalue()
imgs = {n: fox(n) for n in SIZES}
data = [png(imgs[n]) for n in SIZES]
off = 6 + 16 * len(SIZES); head = struct.pack('<HHH', 0, 1, len(SIZES))
for n, b in zip(SIZES, data):
    head += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(b), off); off += len(b)
open('kit.ico', 'wb').write(head + b''.join(data))
