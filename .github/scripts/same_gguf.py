"""Check that two sets of GGUF files hold exactly the same model.

    python same_gguf.py A.gguf [A2.gguf ...] -- B-00001-of-0000N.gguf [B-00002... ...]

Each side is one GGUF file or the files of a split model. Compares every
metadata key and value (except the split.* keys the split format adds) and
every tensor's name, type, shape and data bytes. Exits 1 on any difference.
A byte-for-byte comparison of a re-merged file does not work: the merge tool
may lay out the header and padding differently.

Needs the `gguf` package (llama.cpp's own reader).
"""

import hashlib
import sys

from gguf import GGUFReader

CHUNK = 64 << 20


def metadata(reader):
    out = {}
    for name, field in reader.fields.items():
        if name.startswith("split.") or name.startswith("GGUF."):
            continue
        value = field.contents()
        out[name] = value.tolist() if hasattr(value, "tolist") else value
    return out


def tensors(path, reader):
    out = {}
    with open(path, "rb") as f:
        for t in reader.tensors:
            h = hashlib.sha256()
            f.seek(t.data_offset)
            left = t.n_bytes
            while left:
                block = f.read(min(CHUNK, left))
                if not block:
                    raise SystemExit(f"{path}: tensor {t.name} is cut short")
                h.update(block)
                left -= len(block)
            out[t.name] = (t.tensor_type.name, tuple(int(d) for d in t.shape), t.n_bytes, h.hexdigest())
    return out


def load(paths):
    meta, all_tensors = {}, {}
    for path in paths:
        reader = GGUFReader(path)
        meta.update(metadata(reader))
        for name, info in tensors(path, reader).items():
            if name in all_tensors:
                raise SystemExit(f"tensor {name} appears in more than one file")
            all_tensors[name] = info
    return meta, all_tensors


def main(a_paths, b_paths):
    a_meta, a_tensors = load(a_paths)
    b_meta, b_tensors = load(b_paths)
    problems = []
    for key in sorted(set(a_meta) | set(b_meta)):
        if a_meta.get(key) != b_meta.get(key):
            problems.append(f"metadata {key}: {str(a_meta.get(key))[:80]!r} vs {str(b_meta.get(key))[:80]!r}")
    for name in sorted(set(a_tensors) | set(b_tensors)):
        if a_tensors.get(name) != b_tensors.get(name):
            problems.append(f"tensor {name}: {a_tensors.get(name)} vs {b_tensors.get(name)}")
    if problems:
        print("\n".join(problems[:50]))
        raise SystemExit(f"{len(problems)} difference(s)")
    total = sum(info[2] for info in a_tensors.values())
    print(f"same model: {len(a_tensors)} tensors ({total} bytes of tensor data) and {len(a_meta)} metadata keys identical")


if __name__ == "__main__":
    args = sys.argv[1:]
    if "--" not in args or args.index("--") == 0 or args.index("--") == len(args) - 1:
        raise SystemExit(__doc__)
    i = args.index("--")
    main(args[:i], args[i + 1:])
