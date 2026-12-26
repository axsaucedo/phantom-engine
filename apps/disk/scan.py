#!/usr/bin/env python3
"""The space of a folder as a tree that is small enough to look at: scan.py FOLDER, or "-" for an export that comes on standard input.

Reads the export of disk-usage (the format of ncdu 1.2, one entry a line) as it comes, and prints one JSON object. What is too small to be seen is
summed up, so every folder still adds up to the byte. DISK_USAGE names another program, NODES another limit."""
import heapq, json, os, subprocess, sys

PROGRAM = os.environ.get("DISK_USAGE", "target/release/disk-usage")
NODES = int(os.environ.get("NODES", 20000))
# In one folder no more than this are ever shown, and a folder can have a million files.
CHILDREN = 400

KINDS = {k: name for name, all in {
    "code": "c cc cpp css go h hpp html java js jsx kt lua m mm php pl py rb rs scala sh sql swift ts tsx vue zig zsh",
    "text": "csv doc docx json jsonl log md pdf ppt pptx rst tex toml txt xls xlsx xml yaml yml",
    "media": "aac aif avi flac gif heic icns jpeg jpg m4a mkv mov mp3 mp4 ogg png psd raw svg tif tiff wav webm webp",
    "archive": "7z br bz2 crate dmg gz iso jar pkg rar tar tgz whl xz zip zst",
    "data": "arrow bin db duckdb gguf idx npy npz onnx pack parquet pickle pkl pt rgba safetensors sqlite sqlite3 wal",
    "built": "a class dll dylib exe lib o obj pdb pyc rlib rmeta so wasm",
}.items() for k in all.split()}


class Folder:
    __slots__ = "name size own files kids small small_files errors count dev".split()

    def __init__(self, name, size, errors, dev):
        self.name, self.size, self.own, self.files, self.kids, self.small, self.small_files, self.errors, self.count, self.dev = name, size, size, 0, [], 0, 0, errors, 0, dev

    def add(self, size, files, node):
        """Keeps the largest, and the sum of the others."""
        self.size += size
        self.files += files
        self.count += 1
        item = (size, self.count, files, node)
        if len(self.kids) < CHILDREN:
            heapq.heappush(self.kids, item)
        else:
            out = heapq.heappushpop(self.kids, item)
            self.small += out[0]
            self.small_files += out[2]


def read(lines):
    """One pass. A line is "[" for a folder that opens, an object, and a "]" for each that closes."""
    stack, seen, root = [], set(), None
    for line in lines:
        line = line.strip()
        a, b = line.find("{"), line.rfind("}")
        if a < 0 or '"progname"' in line:
            continue
        entry = json.loads(line[a:b + 1], strict=False)
        size, errors = entry.get("dsize", 0), int(bool(entry.get("read_error")))
        dev = entry.get("dev", stack[-1].dev if stack else 0)
        if line.startswith("["):
            stack.append(Folder(entry["name"], size, errors, dev))
        else:
            if entry.get("nlink", 1) > 1 or entry.get("hlnkc"):
                # Several names of one file take its space once.
                key = (dev, entry.get("ino"))
                size = 0 if key in seen else size
                seen.add(key)
            name = entry["name"]
            stack[-1].errors += errors
            stack[-1].add(size, 1, (name, KINDS.get(name.rpartition(".")[2].lower(), "other") if "." in name else "other"))
        for _ in range(line[b + 1:].count("]")):
            if not stack:
                break
            done = stack.pop()
            if stack:
                stack[-1].errors += done.errors
                stack[-1].add(done.size, done.files, done)
            else:
                root = done
    if root is None:
        raise ValueError("the scan ended before it was whole")
    return root


def cut(root):
    """The largest first until there are enough. A folder that is not opened keeps its sum."""
    count, top = 1, {"n": root.name, "s": root.size, "f": root.files, "d": 1}
    queue = [(-root.size, 0, root, top)]
    while queue:
        _, _, folder, out = heapq.heappop(queue)
        if folder.errors:
            out["e"] = folder.errors   # so many places in it could not be read
        # Below a hundred thousandth of the whole nobody sees a block.
        least = root.size // 100000 if count < NODES else float("inf")
        kids, rest, rest_files = [], folder.small, folder.small_files
        for size, _, files, node in sorted(folder.kids, key=lambda k: -k[0]):
            if size <= least or count >= NODES:
                rest += size
                rest_files += files
                continue
            count += 1
            if isinstance(node, Folder):
                one = {"n": node.name, "s": size, "f": files, "d": 1}
                heapq.heappush(queue, (-size, count, node, one))
            else:
                one = {"n": node[0], "s": size, "f": files, "k": node[1]}
            kids.append(one)
        out["c"], out["r"], out["o"] = kids, [rest, rest_files], folder.own
        folder.kids = None
    return top, count


def main():
    if len(sys.argv) != 2:
        sys.exit("scan.py FOLDER, or - for an export on standard input")
    if sys.argv[1] == "-":
        root = read(sys.stdin)
    else:
        if not os.path.isdir(sys.argv[1]):
            sys.exit(f"{sys.argv[1]} is no folder")
        p = subprocess.Popen([PROGRAM, "--json", sys.argv[1]], stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="surrogateescape")
        root = read(p.stdout)
        p.wait()
    tree, count = cut(root)
    json.dump({"total": root.size, "files": root.files, "nodes": count, "tree": tree}, sys.stdout, separators=(",", ":"))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as e:
        sys.exit(f"scan.py: {e}")
    except (LookupError, TypeError, AttributeError):
        sys.exit("scan.py: this is no export of ncdu")
