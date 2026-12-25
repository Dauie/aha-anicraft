"""Rebuild Aha Flipbook channel icons from the approved, native-size RGBA exports."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]
BASE = 'assets/app-icon/'
SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
SLOTS = dict(icp4=16, icp5=32, ic11=32, icp6=64, ic12=64, ic07=128,
             ic08=256, ic13=256, ic09=512, ic14=512, ic10=1024)
SIGNATURE = b'\x89PNG\r\n\x1a\n'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def chunk(tag, data):
    return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))


def header(size):
    return SIGNATURE + chunk(b'IHDR', struct.pack('>II5B', size, size, 8, 6, 0, 0, 0))


def decode(raw, size):
    prefix = header(size)
    if not raw.startswith(prefix):
        raise ValueError(f'expected {size}px noninterlaced RGBA8 PNG')
    pos = len(prefix)
    compressed = bytearray()
    while pos < len(raw):
        length, tag = struct.unpack_from('>I4s', raw, pos)
        part = raw[pos+8:pos+8+length]
        end = pos + length + 12
        if raw[pos:end] != chunk(tag, part):
            raise ValueError('bad PNG chunk')
        if tag == b'IDAT':
            compressed.extend(part)
        elif tag == b'IEND':
            if end != len(raw) or part:
                raise ValueError('bad PNG end')
            break
        pos = end
    else:
        raise ValueError('missing PNG end')
    stride = size * 4
    data = zlib.decompress(compressed)
    if len(data) != (stride + 1) * size:
        raise ValueError('wrong PNG image length')
    rows = []
    prev = bytearray(stride)
    for index in range(0, len(data), stride + 1):
        mode = data[index]
        row = bytearray(data[index+1:index+1+stride])
        if mode > 4:
            raise ValueError('unknown PNG filter')
        if mode:
            for i in range(stride):
                left, above, corner = row[i-4] if i >= 4 else 0, prev[i], prev[i-4] if i >= 4 else 0
                if mode == 4:
                    p = left + above - corner
                    a, b, c = abs(p-left), abs(p-above), abs(p-corner)
                    delta = left if a <= b and a <= c else above if b <= c else corner
                else:
                    delta = (left, above, (left + above) // 2)[mode-1]
                row[i] = (row[i] + delta) & 255
        rows.append(row)
        prev = row
    return rows


def encode(rows):
    payload = zlib.compress(b''.join(b'\0' + row for row in rows), 9)
    return header(len(rows)) + chunk(b'IDAT', payload) + chunk(b'IEND', b'')


def night(rows):
    # Cool violet-blue variant. Preserve the exact coverage, including transparent edges.
    output = []
    for row in rows:
        result = bytearray(row)
        for i in range(0, len(row), 4):
            if row[i+3]:
                r, g, b = row[i:i+3]
                result[i:i+3] = bytes(((3*r + b)//6, (3*g + b)//5, (3*b + 255)//4))
        output.append(result)
    return output


def reduce(rows, factor):
    # Average in premultiplied space, then unpremultiply once per destination pixel.
    if len(rows) % factor:
        raise ValueError('non-integral reduction')
    result = []
    for top in range(0, len(rows), factor):
        out = bytearray()
        for left in range(0, 4*len(rows), 4*factor):
            r = g = b = a = 0
            for row in rows[top:top+factor]:
                for i in range(left, left+factor*4, 4):
                    w = row[i+3]
                    r += row[i]*w
                    g += row[i+1]*w
                    b += row[i+2]*w
                    a += w
            alpha = (a + factor*factor//2)//(factor*factor)
            out.extend(((r+a//2)//a, (g+a//2)//a, (b+a//2)//a, alpha) if alpha else (0, 0, 0, 0))
        result.append(out)
    return result


def ico(images):
    table = bytearray(struct.pack('<HHH', 0, 1, len(SIZES)))
    payload = bytearray()
    for size in SIZES:
        data = images[size]
        table.extend(struct.pack('<BBBBHHII', size % 256, size % 256, 0, 0, 1, 32,
                                 len(data), 6 + 16*len(SIZES) + len(payload)))
        payload.extend(data)
    return table + payload


def build(read):
    inputs = {}

    def source(path, size):
        raw = read(BASE + path)
        inputs[BASE + path] = {'sha256': digest(raw)}
        return decode(raw, size)

    stable = {s: source(f'hicolor/{s}x{s}/apps/ai.storyteller.anicraft.png', s)
              for s in SIZES if s not in (20, 40)}
    # The 20 and 40 px Windows frames are sampled from the native 256 px export.
    for size in (20, 40):
        # 5x subdivision makes each destination pixel span exactly 64 or 32 subpixels.
        expanded = [b''.join(row[i:i+4]*5 for i in range(0, len(row), 4)) for row in stable[256]]
        stable[size] = reduce([row for row in expanded for _ in range(5)], 1280//size)
    variants = {n: encode(night(rows)) for n, rows in stable.items()}
    mac = source('anicraft-padded-1024.png', 1024)
    for i, row in enumerate(mac):
        if any(row[3::4] if i < 100 or i >= 924 else row[3:400:4] + row[3699::4]):
            raise ValueError('macOS margin is not transparent')
    layer = night(mac)
    slots = {1024: encode(layer)}
    while len(layer) > 16:
        layer = reduce(layer, 2)
        slots[len(layer)] = encode(layer)
    payload = b''.join(struct.pack('>4sI', tag.encode(), 8+len(slots[n])) + slots[n]
                       for tag, n in SLOTS.items())
    files = {BASE+'anicraft.ico': bytes(ico({n: encode(rows) for n, rows in stable.items()})),
             BASE+'anicraft-nightly.ico': bytes(ico(variants)),
             BASE+'anicraft-nightly.png': variants[256],
             BASE+'anicraft-nightly-1024.png': slots[1024],
             BASE+'anicraft-nightly.icns': struct.pack('>4sI', b'icns', len(payload)+8) + payload}
    record = {'title': 'Aha Flipbook Nightly icons', 'author': 'Aha Studio contributors',
              'license': 'MIT OR Apache-2.0', 'inputs': inputs,
              'method': {'kind': 'Aha Flipbook RGBA exports; cool Nightly tint with unchanged alpha',
                         'transform': 'floor((3R+B)/6), floor((3G+B)/5), floor((3B+255)/4); premultiplied box reduction',
                         'generator_sha256': digest(read('scripts/flipbook_icons.py'))},
              'outputs': {p: digest(b) for p, b in files.items() if '-nightly' in p},
              'ico_frame_sizes': SIZES, 'icns_png_slots': SLOTS}
    files[BASE+'nightly-provenance.json'] = (json.dumps(record, indent=2) + '\n').encode()
    return files


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='verify without writing')
    args = parser.parse_args()
    for name, data in build(lambda p: (ROOT / p).read_bytes()).items():
        if args.check:
            if (ROOT / name).read_bytes() != data:
                raise SystemExit(f'stale artwork: {name}')
        else:
            (ROOT / name).write_bytes(data)
