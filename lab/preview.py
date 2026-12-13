"""Draw a .cells file as a PNG, the way a good terminal draws it: block
elements as exact rectangles (as Ghostty and kitty draw them), braille as
round dots, ASCII in DejaVu Sans Mono. Cells are 8x16 pixels.

  python3 -I preview.py IN.cells OUT.png
"""
import sys
from PIL import Image, ImageDraw, ImageFont

CW, CH = 8, 16
lines = open(sys.argv[1]).read().split('\n')
kind, bw, bh, cols, rows = lines[0].split()
bw, bh, cols, rows = int(bw), int(bh), int(cols), int(rows)
img = Image.new('RGB', (cols * CW, rows * CH))
d = ImageDraw.Draw(img)
font = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 13)
BR = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]  # braille bit -> (col,row)
for i, ln in enumerate(lines[1:1 + cols * rows]):
    cp, mask, fg, bg = ln.split()
    cp, mask = int(cp), int(mask)
    fg = tuple(int(fg[k:k + 2], 16) for k in (0, 2, 4))
    bg = tuple(int(bg[k:k + 2], 16) for k in (0, 2, 4))
    x0, y0 = (i % cols) * CW, (i // cols) * CH
    d.rectangle([x0, y0, x0 + CW - 1, y0 + CH - 1], fill=bg)
    if kind == 'block':
        sw, sh = CW / bw, CH / bh
        for k in range(bw * bh):
            if mask >> k & 1:
                c, r = k % bw, k // bw
                d.rectangle([x0 + round(c * sw), y0 + round(r * sh), x0 + round((c + 1) * sw) - 1, y0 + round((r + 1) * sh) - 1], fill=fg)
    elif kind == 'braille':
        for b, (c, r) in enumerate(BR):
            if mask >> b & 1:
                cx, cy = x0 + 2 + c * 4, y0 + 2 + r * 4
                d.ellipse([cx - 1, cy - 1, cx + 1, cy + 1], fill=fg)
    else:
        d.text((x0, y0), chr(cp), font=font, fill=fg)
img.save(sys.argv[2])
