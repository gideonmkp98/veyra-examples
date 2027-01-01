"""Bake original stylized PNG textures and UVs into a fresh Sculta GLB."""

import argparse
import json
import math
from pathlib import Path
import struct
import zlib

SIZE = 128
PALETTES = {
    "clay": ((173, 104, 85), "brick"),
    "painted door": ((88, 132, 112), "wood"),
    "sandstone": ((183, 162, 135), "stone"),
    "terracotta": ((168, 74, 57), "tile"),
    "linen plaster": ((236, 214, 174), "plaster"),
    "amber glass": ((246, 173, 76), "glass"),
    "honey wood": ((166, 115, 64), "wood"),
    "brass": ((220, 165, 80), "glass"),
    "bark": ((122, 80, 52), "bark"),
    "forest": ((62, 105, 74), "pine"),
    "moss": ((83, 130, 77), "pine"),
    "sage": ((115, 151, 87), "pine"),
    "pumpkin": ((235, 135, 47), "pumpkin"),
    "ochre": ((210, 101, 34), "pumpkin"),
    "stem": ((105, 119, 62), "bark"),
    "cream root": ((232, 214, 173), "root"),
    "pink shoulder": ((176, 88, 139), "root"),
    "leaf": ((82, 142, 71), "leaf"),
    "new leaf": ((117, 163, 72), "leaf"),
}


def noise(x, y):
    value = ((x * 374761393) ^ (y * 668265263)) & 0xFFFFFFFF
    value = ((value ^ (value >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((value ^ (value >> 16)) & 255) / 255 - 0.5


def texture_pixel(x, y, style):
    u, v = x / SIZE, y / SIZE
    grain = noise(x, y) * 7
    cloud = 5 * math.sin(21 * u + 2.8 * math.sin(16 * v)) + 4 * math.cos(29 * v - 17 * u)
    if style in {"tile", "brick", "stone"}:
        columns, rows = {"tile": (8, 8), "brick": (3, 6), "stone": (12, 2)}[style]
        row = int(v * rows)
        shifted = u * columns + 0.5 * (row % 2)
        col = int(shifted)
        a, b = shifted % 1, (v * rows) % 1
        if style == "tile":
            b += 0.12 * math.sin(math.pi * a)
        if b < 0.085 or b > 1 or a < 0.055:
            return -34 + grain
        if b < 0.16 or a < 0.11:
            return 15 + grain
        return noise(col, row) * 32 + cloud * 0.55 + grain - 7 * b
    if style in {"wood", "bark"}:
        plank = (u * (5 if style == "wood" else 9)) % 1
        fiber = math.sin(125 * u + 1.8 * math.sin(10 * v) + 1.2 * math.cos(18 * v + 40 * u))
        return 9 * fiber + cloud + grain - (25 if plank < 0.055 else 0)
    if style == "pine":
        row = int(v * 17)
        needle = math.sin(145 * u + 9 * math.sin(77 * v) + row * 1.2)
        return 9 * needle + 8 * math.sin(105 * v) + cloud + grain
    if style == "glass":
        reflection = (u - 0.72 * v) % 1
        return 26 * (1 - v) + (19 if 0.12 < reflection < 0.20 else 0) + cloud * 0.4
    if style == "pumpkin":
        return 12 * math.cos(37.7 * u + 0.8 * math.sin(3.14 * v)) + cloud + grain
    if style == "leaf":
        midrib = 18 * max(0, 1 - abs(u - 0.5) * 29)
        veins = 8 * max(0, math.cos(115 * v - 27 * abs(u - 0.5))) ** 5
        return midrib + veins + cloud - 13 * abs(2 * u - 1) + grain
    if style == "root":
        freckles = -12 if noise(x // 2, y // 2) > 0.46 else 0
        return cloud + grain + freckles - 10 * v
    return cloud + grain


def png_texture(material):
    base, style = PALETTES[material]

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    scanlines = bytearray()
    for y in range(SIZE):
        scanlines.append(0)
        for x in range(SIZE):
            tone = texture_pixel(x, y, style)
            scanlines.extend(max(0, min(255, round(channel + tone))) for channel in base)
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(
        b"IDAT", zlib.compress(scanlines, 9)
    ) + chunk(b"IEND", b"")


def accessor_rows(gltf, blob, index):
    accessor = gltf["accessors"][index]
    view = gltf["bufferViews"][accessor["bufferView"]]
    arity = {"SCALAR": 1, "VEC3": 3}[accessor["type"]]
    unit = {5123: "H", 5125: "I", 5126: "f"}[accessor["componentType"]]
    layout = struct.Struct("<" + unit * arity)
    offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    stride = view.get("byteStride", layout.size)
    return [layout.unpack_from(blob, offset + i * stride) for i in range(accessor["count"])]


def bake(source, destination):
    data = source.read_bytes()
    magic, version, _, json_length, json_tag = struct.unpack_from("<4sIIII", data)
    if (magic, version, json_tag) != (b"glTF", 2, 0x4E4F534A):
        raise ValueError(f"{source} is geen GLB 2.0")
    gltf = json.loads(data[20:20 + json_length])
    blob = bytearray(data[28 + json_length:])

    def add_view(payload):
        blob.extend(bytes(-len(blob) % 4))
        index = len(gltf["bufferViews"])
        gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(blob), "byteLength": len(payload)})
        blob.extend(payload)
        return index

    def add_floats(rows, kind):
        values = [value for row in rows for value in row]
        view = add_view(struct.pack(f"<{len(values)}f", *values))
        index = len(gltf["accessors"])
        accessor = {"bufferView": view, "componentType": 5126, "count": len(rows), "type": kind}
        if kind == "VEC3":
            accessor.update(min=list(map(min, zip(*rows))), max=list(map(max, zip(*rows))))
        gltf["accessors"].append(accessor)
        return index

    gltf.update(images=[], textures=[], samplers=[{"magFilter": 9729, "minFilter": 9729}])
    for material in gltf["materials"]:
        name = material["name"]
        view = add_view(png_texture(name))
        index = len(gltf["images"])
        gltf["images"].append({"name": name, "mimeType": "image/png", "bufferView": view})
        gltf["textures"].append({"source": index, "sampler": 0})
        material["pbrMetallicRoughness"].update(
            baseColorFactor=[1, 1, 1, 1], baseColorTexture={"index": index},
        )

    for mesh in gltf["meshes"]:
        for primitive in mesh["primitives"]:
            attributes = primitive["attributes"]
            positions = accessor_rows(gltf, blob, attributes["POSITION"])
            normals = accessor_rows(gltf, blob, attributes["NORMAL"])
            indices = [row[0] for row in accessor_rows(gltf, blob, primitive.pop("indices"))]
            low, high = list(map(min, zip(*positions))), list(map(max, zip(*positions)))
            scale = [max(end - start, 1e-6) for start, end in zip(low, high)]
            name = gltf["materials"][primitive["material"]]["name"]
            uvs = []
            for start in range(0, len(indices), 3):
                triangle = indices[start:start + 3]
                axis = max(range(3), key=lambda a: abs(sum(normals[i][a] for i in triangle)))
                axes = [(2, 1), (0, 2), (0, 1)][axis]
                if name == "terracotta" and axis != 2:
                    axes = (2, 0)
                for i in triangle:
                    u, v = axes
                    p = positions[i]
                    uvs.append(((p[u] - low[u]) / scale[u], (high[v] - p[v]) / scale[v]))
            primitive["attributes"] = {
                "POSITION": add_floats([positions[i] for i in indices], "VEC3"),
                "NORMAL": add_floats([normals[i] for i in indices], "VEC3"),
                "TEXCOORD_0": add_floats(uvs, "VEC2"),
            }

    blob.extend(bytes(-len(blob) % 4))
    gltf["buffers"][0]["byteLength"] = len(blob)
    document = json.dumps(gltf, separators=(",", ":"), allow_nan=False).encode()
    document += b" " * (-len(document) % 4)
    header = struct.pack("<4sIIII", b"glTF", 2, 28 + len(document) + len(blob), len(document), json_tag)
    destination.write_bytes(header + document + struct.pack("<II", len(blob), 0x004E4942) + blob)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    bake(args.source, args.destination)
