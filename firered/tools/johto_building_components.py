"""Editable indexed-pixel components shared by the map editor and exporter."""
from PIL import Image, ImageDraw

PART_SIZES = {'roof': (8, 6), 'ridge': (8, 4), 'plaster': (16, 16),
              'cladding': (16, 8), 'foundation': (16, 4), 'window': (16, 16),
              'door': (16, 32), 'chimney': (12, 16)}


def encode(im):
    return [''.join(format(im.getpixel((x, y)), 'x') for x in range(im.width))
            for y in range(im.height)]


def decode(rows):
    im = Image.new('P', (len(rows[0]), len(rows)))
    im.putdata([int(c, 16) for row in rows for c in row])
    return im


def default_house_document():
    palette = ['#000000', '#a7b9aa', '#7b9989', '#4f7165', '#344f46', '#626c64',
               '#f3e7be', '#dbcc9f', '#bca878', '#bb9154', '#895d32', '#523923',
               '#b0d0d1', '#599bb1', '#365e75', '#232e2b']
    parts = {}
    for name, size in PART_SIZES.items():
        im = Image.new('P', size); d = ImageDraw.Draw(im)
        if name == 'roof':
            im = decode(['12222224', '23333334', '23333334', '33333344', '34444445', '45555555'])
        elif name == 'ridge':
            im = decode(['11111114', '12222224', '23333334', '44444445'])
        elif name == 'plaster':
            d.rectangle((0, 0, 15, 15), fill=6)
            d.rectangle((3, 4, 5, 5), fill=7); d.rectangle((11, 12, 13, 12), fill=7)
        elif name == 'cladding':
            d.rectangle((0, 0, 15, 7), fill=9)
            d.line((0, 0, 15, 0), fill=8); d.line((0, 7, 15, 7), fill=10)
            d.line((5, 4, 10, 4), fill=10)
        elif name == 'foundation':
            d.rectangle((0, 0, 15, 3), fill=5)
            d.line((0, 0, 15, 0), fill=1); d.line((1, 1, 13, 1), fill=1)
            d.line((14, 1, 14, 3), fill=15); d.line((0, 3, 15, 3), fill=15)
        elif name == 'window':
            d.rectangle((0, 0, 15, 15), fill=11)
            d.rectangle((1, 0, 14, 1), fill=8)
            d.rectangle((2, 2, 13, 12), fill=14)
            d.rectangle((3, 3, 12, 11), fill=13)
            for x, y in [(4, 5), (5, 4), (10, 8), (11, 7), (5, 10), (6, 9)]:
                d.point((x, y), fill=12)
            d.line((7, 2, 7, 12), fill=10); d.line((8, 2, 8, 12), fill=9)
            d.line((1, 13, 14, 13), fill=9); d.line((0, 14, 15, 14), fill=8)
        elif name == 'door':
            d.rectangle((1, 7, 15, 31), fill=11)
            d.line((2, 8, 14, 8), fill=8); d.line((2, 9, 2, 30), fill=9)
            d.rectangle((3, 10, 14, 29), fill=10)
            for x0, x1 in [(5, 7), (10, 12)]:
                for y0, y1 in [(12, 19), (22, 27)]:
                    d.rectangle((x0, y0, x1, y1), fill=11)
                    d.line((x0, y0, x0, y1), fill=9)
                    d.line((x0, y1, x1, y1), fill=9)
            d.rectangle((3, 20, 4, 21), fill=1); d.point((3, 20), fill=12)
            d.line((3, 30, 14, 30), fill=1)
        elif name == 'chimney':
            d.rectangle((2, 3, 9, 15), fill=11)
            d.rectangle((3, 4, 8, 14), fill=9)
            for y in (6, 10, 14): d.line((3, y, 8, y), fill=10)
            d.rectangle((0, 0, 11, 3), fill=5)
            d.line((1, 0, 10, 0), fill=1); d.rectangle((3, 1, 8, 2), fill=15)
        parts[name] = encode(im)
    return dict(version=1, id='azalea-houses', kind='building', style='legacy',
                palette=palette, parts=parts, roof_course=5, wall='plaster',
                reference='azalea-house-concept-v1.png')


def house_image(doc, height=3, door=1, kind='kiln'):
    """Assemble the same components at fixed OW/door scale for all variants."""
    w, h = 64, height * 16
    rh = h - 28
    parts = {name: decode(rows) for name, rows in doc['parts'].items()}
    im = Image.new('P', (w, h)); d = ImageDraw.Draw(im)

    def paste(name, x, y):
        part = parts[name]
        im.paste(part, (x, y), Image.frombytes('L', part.size, bytes(255 if v else 0 for v in part.tobytes())))

    d.rectangle((3, rh, 60, h - 1), fill=11)
    for y in range(rh, h - 4, 16):
        for x in range(5, 59, 16): paste('plaster', x, y)
    d.rectangle((59, rh, 60, h - 1), fill=11)
    for x in range(4, 60, 16):
        paste('cladding', x, h - 12); paste('foundation', x, h - 4)
    # Clip repeating facade materials to the structural wall bounds.
    d.rectangle((0, rh, 2, h - 1), fill=0)
    d.rectangle((61, rh, 63, h - 1), fill=0)
    d.line((60, rh, 60, h - 1), fill=11)
    for x in (4, 58):
        d.line((x, rh, x, h - 5), fill=10)
        d.line((x + 1, rh, x + 1, h - 5), fill=8)
    roof = Image.new('P', (w, rh + 1), 4)
    mask = Image.new('L', roof.size); md = ImageDraw.Draw(mask)
    md.polygon([(6, 1), (57, 1), (63, rh - 4), (63, rh), (0, rh), (0, rh - 4)], fill=255)
    for row, y in enumerate(range(1, rh - 3, doc['roof_course'])):
        for x in range(-4 if row % 2 else 0, w, 8): roof.paste(parts['roof'], (x, y))
    im.paste(roof, (0, 0), mask)
    for x in range(8, 56, 8): paste('ridge', x, 0)
    d.line((1, rh - 2, 62, rh - 2), fill=2)
    d.line((0, rh - 1, 63, rh - 1), fill=4)
    d.line((1, rh, 62, rh), fill=15)
    d.line((4, rh + 1, 59, rh + 1), fill=11)
    d.line((6, rh + 2, 57, rh + 2), fill=7)
    for x in (8, 42):
        if x + 16 <= door * 16 or x >= door * 16 + 16: paste('window', x, h - 24)
    paste('door', door * 16, h - 32)
    if kind == 'kiln': paste('chimney', 44, 0)
    if kind == 'kurt':
        d.rectangle((2, h - 15, 13, h - 6), fill=11)
        d.rectangle((3, h - 14, 12, h - 7), fill=9)
        d.ellipse((5, h - 13, 10, h - 8), fill=6)
        d.line((5, h - 10, 10, h - 10), fill=10)
    return im
