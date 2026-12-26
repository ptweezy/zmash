#!/usr/bin/env python3
"""repeats.py DIR - makes files of 1 MiB that consist of long matches, for the benchmark. Such data ought to be the easiest of all,
but many compressors take as long for it as for any other, or write more than they need to."""
import pathlib, random, sys

SIZE = 1 << 20
WIDTH = 640 * 3  # of the screenshot, in bytes


def until_full(more):
    out = bytearray()
    while len(out) < SIZE:
        out += more(out)
    return bytes(out)


def screen(r):
    """Areas of one color, rows that come again and again, and text in some of them"""
    rows, row = [], b""
    for y in range(SIZE // WIDTH + 1):
        if y % 20 == 0:
            row = b"".join(bytes(r.randrange(8) * 32 for _ in "rgb") * r.randrange(4, 200) for _ in range(160))[:WIDTH]
        new = bytearray(row)
        for _ in range(60 if y % 20 in (5, 6, 7, 8) else 0):
            i = r.randrange(WIDTH // 3) * 3
            new[i : i + 3] = bytes(3)
        rows.append(bytes(new))
    return rows


def filtered(rows):
    """As in a PNG file with the filter "Sub": the difference to the pixel before each one"""
    return b"".join(b"\1" + row[:3] + bytes((a - b) & 255 for a, b in zip(row[3:], row)) for row in rows)


def copies(r, page, changes):
    """The same page again and again, with so many bytes that change each time and stay like that"""
    page = bytearray(page)

    def more(_):
        for _ in range(changes):
            page[r.randrange(len(page))] = r.randrange(256)
        return page

    return until_full(more)


def gaps(r):
    """Long matches at any distance with a few new bytes between them"""

    def more(out):
        if len(out) < 20000:
            return r.randbytes(20000)
        offset = r.randrange(1, 20000)
        part = out[-offset:][: 20 + int(r.expovariate(1 / 1500))]
        return part + r.randbytes(r.randrange(1, 30))

    return until_full(more)


def log(r):
    pages, line = ["/health", "/metrics", "/api/v1/items", "/static/app.js"], 0

    def more(_):
        return (
            f'{1700000000 + r.random() * 9:.3f} level=info service=frontend instance=frontend-7d9c5b6f4-x2x{r.randrange(4)} msg="request completed" '
            f'method=GET path={r.choice(pages)} status=200 bytes={r.randrange(5000)} duration_ms={r.randrange(60)} user_agent="probe/1.27"\n'
        ).encode()

    return until_full(more)


def table(r):
    def more(_):
        state = r.choice(["ok", "failed", "waiting"])
        return (
            f'      <tr class="row">\n        <td class="cell name">{r.choice(["alpha", "beta", "gamma", "delta"])}</td>\n'
            f'        <td class="cell number">{r.randrange(10000)}</td>\n'
            f'        <td class="cell state"><span class="badge badge-{state}">{state}</span></td>\n      </tr>\n'
        ).encode()

    return until_full(more)


def kinds():
    r = random.Random(1)
    block = r.randbytes(8192)
    changed = [bytes(b ^ (1 + i % 100) if k % 13 == i % 13 else b for k, b in enumerate(block)) for i in range(64)]
    rows = screen(r)
    yield "runs", until_full(lambda _: bytes([r.randrange(4) * 60]) * int(r.expovariate(1 / 400) + 1))
    yield "bitmap", b"".join(b"\xff" * 2700 + bytes([y // 4]) * 900 + bytes(496) for y in range(256))
    yield "disk", until_full(lambda out: (b"HEADER%06d" % len(out) + r.randbytes(20)).ljust(4096, b"\0"))
    yield "flash", copies(r, b"\xff" * SIZE, 1000)
    yield "screen", b"".join(rows)
    yield "screen.png", filtered(rows)
    yield "log", log(r)
    yield "table.html", table(r)
    yield "gaps", gaps(r)
    yield "pages", copies(r, r.randbytes(600) + bytes(3496), 3)
    yield "far", copies(r, r.randbytes(32000), 60)
    yield "farthest", copies(r, r.randbytes(32768), 0)
    yield "changes", b"".join(block + x for x in changed)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folder = pathlib.Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    for name, data in kinds():
        (folder / name).write_bytes(data[:SIZE])


main()
