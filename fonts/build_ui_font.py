"""Regenerate TerraSprite's UI font with Python 3 (no build-time dependencies).

Each hex digit is a row of pixels, most significant visible bit on the left.
Negative offsets lower descenders. The em is ten rows, matching pixel::TYPE.
"""
from pathlib import Path
from struct import pack

def be(fmt, *values):
    return pack(">" + fmt, *values)

def pad(data):
    return data + bytes(-len(data) % 4)

def checksum(data):
    return sum(int.from_bytes(data[i:i+4], "big") for i in range(0, len(data), 4)) & 0xffffffff

rows = {
    " ": "0", "!": "111101", '"': "550000", "#": "5f55f5", "$": "2763172",
    "%": "9012489", "&": "48a49e", "'": "110000", "(": "122221", ")": "211112",
    "*": "052750", "+": "002720", ",": "12", "-": "00700", ".": "1", "/": "112244",
    "0": "699996", "1": "262227", "2": "69124f", "3": "e1611e", "4": "269f22",
    "5": "f8e11e", "6": "688e96", "7": "f11244", "8": "696996", "9": "699716",
    ":": "1001", ";": "10012", "<": "124210", "=": "07070", ">": "421240", "?": "691201",
    "@": "69bb87",
    "A": "699f99", "B": "e9e99e", "C": "788887", "D": "e9999e", "E": "f8e88f",
    "F": "f8e888", "G": "788b97", "H": "99f999", "I": "722227", "J": "311196",
    "K": "9aca99", "L": "88888f", "M": "9ff999", "N": "9dbb99", "O": "699996",
    "P": "e99e88", "Q": "6999a5", "R": "e99ea9", "S": "78611e", "T": "722222",
    "U": "999996", "V": "999966", "W": "999ff9", "X": "996699", "Y": "996222",
    "Z": "f1248f", "[": "322223", "\\": "442211", "]": "311113", "^": "250000",
    "_": "f", chr(96): "210000", "a": "61757", "b": "446556", "c": "34443",
    "d": "113553", "e": "25743", "f": "127222", "g": "3553116", "h": "446555",
    "i": "101111", "j": "10111112", "k": "445655", "l": "222221", "m": "e9999",
    "n": "65555", "o": "25552", "p": "6556444", "q": "3553111", "r": "65444",
    "s": "34216", "t": "272221", "u": "55553", "v": "55552", "w": "999f6",
    "x": "55255", "y": "5553116", "z": "71247", "{": "124221", "|": "1111111",
    "}": "421124", "~": "05a00", "¡": "101111", "¿": "204896", "«": "5aa5",
    "»": "a55a", "·": "00100", "×": "05250", "÷": "20702", "°": "252000",
    "…": [21], "→": [0, 4, 2, 31, 2, 4], "−": "00700", "±": "2720707",
    "–": "00f00", "—": "00f00", "’": "120000", "‘": "210000", "•": "026200",
    "✓": [1, 2, 20, 8], "ñ": "5a065555", "Ñ": "5a9dbb99",
}
for a, b in zip("áéíóúÁÉÍÓÚ", "aeiouAEIOU"):
    rows[a] = ("12" if b.isupper() else "120") + ("11111" if b == "i" else rows[b])
for a, b in zip("äëïöüÄËÏÖÜ", "aeiouAEIOU"):
    rows[a] = "50" + ("22222" if b == "i" else rows[b])
for accents, mark in [("âêîôûÂÊÎÔÛ","25"), ("àèìòùÀÈÌÒÙ","42"), ("ãẽĩõũÃẼĨÕŨ","5a")]:
    for a,b in zip(accents,"aeiouAEIOU"):
        rows[a] = mark + ("" if b.isupper() else "0") + ("22222" if b == "i" else rows[b])
rows.update({"ç":rows["c"]+"24","Ç":rows["C"]+"24", "œ":[10,21,23,20,11], "Œ":[15,20,23,20,20,15]})
rows["M"] = [17, 27, 21, 17, 17, 17]
rows["W"] = [17, 17, 17, 21, 21, 10]
rows["m"] = [26, 21, 21, 21, 21]
rows["w"] = [17, 17, 21, 21, 10]

def glyph(char, pattern):
    lines = [int(n, 16) for n in pattern] if isinstance(pattern, str) else pattern
    width = max(lines).bit_length()
    baseline = -2 if char in "gjpqyçÇ" else -1 if char in ",;_" else 0
    points = []
    for i, bits in enumerate(reversed(lines)):
        x = 0
        while x < width:
            if bits & (1 << (width - 1 - x)):
                first = x
                while x < width and bits & (1 << (width - 1 - x)):
                    x += 1
                a, b = first * 100, x * 100
                y = (i + baseline) * 100
                points.extend([(a, y), (a, y + 100), (b, y + 100), (b, y)])
            else:
                x += 1
    if not points:
        return b"", 400
    xs, ys = zip(*points)
    data = be("5h", len(points)//4, min(xs), min(ys), max(xs), max(ys))
    data += b"".join(be("H", n) for n in range(3, len(points), 4))
    data += be("H", 0) + bytes([1])*len(points)
    for coords in (xs, ys):
        data += b"".join(be("h", x-y) for x, y in zip(coords, (0,)+coords))
    return pad(data), (width+1)*100

def search(count, stride):
    power = count.bit_length()-1
    block = (1 << power)*stride
    return be("HHH", block, power, count*stride-block)

def generate():
    codes = sorted(map(ord, rows))
    n = len(codes) + 1
    tables = {}
    glyphs = metrics = locations = b""
    for c in [0] + codes:
        data, width = glyph(chr(c), rows.get(chr(c), "f9999f"))
        locations += be("I", len(glyphs))
        glyphs += data
        metrics += be("Hh", width, 0)
    tables["glyf"] = glyphs
    tables["loca"] = locations + be("I", len(glyphs))
    tables["hmtx"] = metrics
    tables["head"] = be("4I2H2Q4h2H3h", 65536, 65536, 0, 0x5f0f3cf5, 3, 1000,
                        0, 0, 0, -200, 500, 800, 0, 10, 2, 1, 0)
    tables["maxp"] = be("I14H", 65536, n, 128, 32, 0, 0, 1, *([0]*8))
    tables["hhea"] = be("I3hH11hH", 65536, 800, -200, 0, 600, 0, 0, 500, 1, 0, 0, 0, 0, 0, 0, 0, n)
    tables["post"] = be("IIhh", 0x30000, 0, -100, 100) + bytes(20)
    tables["OS/2"] = (be("Hh3H", 0, 400, 400, 5, 0) + bytes(32) + be("4I", 3, 0, 0, 0) +
                      b"TSpr" + be("3H3h2H", 64, codes[0], codes[-1], 800, -200, 0, 800, 200))
    names = ["TerraSprite UI", "Regular", "TerraSprite UI 1", "TerraSprite UI", "Version 1.0", "TerraSpriteUI"]
    records = strings = b""
    for i, name in enumerate(names, 1):
        value = name.encode("utf-16-be")
        records += be("6H", 3, 1, 1033, i, len(value), len(strings))
        strings += value
    tables["name"] = be("3H", 0, len(names), 6+len(records)) + records + strings
    spans = be(f"{n}H", *codes, 65535)
    delta = be(f"{n}H", *((i-c)&65535 for i,c in enumerate(codes, 1)), 1)
    tables["cmap"] = (be("4HI4H", 0, 1, 3, 1, 12, 4, 16+8*n, 0, 2*n) + search(n, 2)
                      + spans + bytes(2) + spans + delta + bytes(2*n))
    directory = be("IH", 65536, len(tables)) + search(len(tables), 16)
    body = b""
    for tag, table in sorted(tables.items()):
        offset = 12 + len(tables)*16 + len(body)
        if tag == "head":
            adjustment = offset + 8
        directory += be("4sIII", tag.encode(), checksum(pad(table)), offset, len(table))
        body += pad(table)
    font = bytearray(directory + body)
    font[adjustment:adjustment+4] = be("I", (0xb1b0afba - checksum(font)) & 0xffffffff)
    Path(__file__).with_name("TerraSpriteUI.ttf").write_bytes(font)

if __name__ == "__main__":
    generate()
