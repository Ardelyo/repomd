"""Measures repomd on real repositories.

Runs the real binary on pinned versions of public repositories and counts tokens
in the files it actually writes. Nothing is estimated.

    pip install tiktoken
    cargo build --release -p repomd
    python benchmarks/run.py target/release/repomd

Writes benchmarks/results.json and benchmarks/RESULTS.md.
"""

import json
import platform
import re
import statistics
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import tiktoken

HERE = Path(__file__).resolve().parent
PRESETS = ["light", "medium", "aggressive", "ultra"]
NO_LIMIT = "100000000"  # Nothing is dropped, so every preset covers the same files.
BUDGET = 50_000
TIMED_RUNS = 3

# (repository, tag or commit, main language)
REPOS = [
    ("Ardelyo/fakewriter", "4b0ea9b1b3e3907564057137b69a5ea72812a056", "Python"),
    ("Ardelyo/ourcreativity", "c509ec898552bccba4325d27c9700339218cdede", "TypeScript"),
    ("pallets/flask", "3.0.3", "Python"),
    ("expressjs/express", "4.19.2", "JavaScript"),
    ("colinhacks/zod", "v3.23.8", "TypeScript"),
    ("gin-gonic/gin", "v1.10.0", "Go"),
    ("BurntSushi/ripgrep", "14.1.1", "Rust"),
    ("google/gson", "gson-parent-2.11.0", "Java"),
]

CODE = {".py", ".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs", ".go", ".rs", ".java"}
# Function and type names, found without repomd's own parser so the check is independent.
DEFINITION = re.compile(
    r"^[ \t]*(?:(?:export|default|declare|abstract|public|private|protected|static|final|async|const|unsafe|pub(?:\([^)]*\))?)[ \t]+)*"
    r"(?:def|class|function|fn|func|struct|enum|trait|interface|type)[ \t]+(?:\([^)]*\)[ \t]*)?([A-Za-z_]\w{2,})",
    re.M,
)

encoder = tiktoken.get_encoding("cl100k_base")


def tokens(text):
    return len(encoder.encode(text, disallowed_special=()))


def clone(repo, ref, target):
    git = ["git", "-c", "core.autocrlf=false", "-c", "core.longpaths=true", "-C", str(target)]
    target.mkdir(parents=True)
    for args in (
        ["init", "--quiet"],
        ["fetch", "--quiet", "--depth", "1", f"https://github.com/{repo}", ref],
        ["checkout", "--quiet", "FETCH_HEAD"],
    ):
        subprocess.run(git + args, check=True)


def run(binary, source, output, *options):
    started = time.perf_counter()
    done = subprocess.run(
        [binary, str(source), "-o", str(output), "--json", *options],
        capture_output=True, text=True, encoding="utf-8", check=True,
    )
    return json.loads(done.stdout), output.read_text(encoding="utf-8"), time.perf_counter() - started


def original(source, path):
    """The text a file contributes. Rust test modules inside a file count as tests, which repomd leaves out."""
    text = (source / path).read_text(encoding="utf-8", errors="replace")
    if path.endswith(".rs"):
        text = re.split(r"(?m)^#\[cfg\(test\)\]\nmod \w+ \{", text.replace("\r\n", "\n"))[0]
    return text


def names_kept(source, stats, text):
    """Share of the function and type names in the shown code files that can still be found in the output."""
    names = set()
    for file in stats["file_details"]:
        if Path(file["path"]).suffix in CODE:
            names.update(DEFINITION.findall(original(source, file["path"])))
    words = set(re.findall(r"\w+", text))
    return len(names & words) / max(1, len(names)), len(names)


def measure(binary, repo, ref, language, folder):
    source, output = folder / "source", folder / "out.md"
    row = {"repo": repo, "ref": ref, "language": language, "presets": {}}
    for preset in PRESETS:
        stats, text, _ = run(binary, source, output, "-p", preset, "-t", NO_LIMIT)
        paths = [f["path"] for f in stats["file_details"]]
        if preset == "light":
            row["files"] = len(paths)
            row["raw_tokens"] = sum(tokens(original(source, p)) for p in paths)
            shown = paths
        assert sorted(paths) == sorted(shown), f"{repo}: presets must cover the same files"
        counted = tokens(text)
        assert counted == stats["total_tokens"], f"{repo}: repomd reports {stats['total_tokens']}, counted {counted}"
        kept, total = names_kept(source, stats, text)
        row["names"] = total
        row["presets"][preset] = {
            "tokens": counted,
            "ratio": round(row["raw_tokens"] / counted, 2),
            "names_kept": round(kept, 3),
        }
    times = []
    for _ in range(TIMED_RUNS):
        stats, text, seconds = run(binary, source, output, "-t", str(BUDGET))
        times.append(seconds)
    counted = tokens(text)
    assert counted <= BUDGET, f"{repo}: {counted} tokens do not fit {BUDGET}"
    row["budget"] = {
        "limit": BUDGET,
        "tokens": counted,
        "complete": sum(f["detail"] == "full" for f in stats["file_details"]),
        "files": stats["files_included"],
        "seconds": round(statistics.median(times), 2),
    }
    return row


def percent(x):
    return f"{x * 100:.0f}%"


def report(rows, version):
    def ratio(row, preset):
        return row["presets"][preset]["ratio"]

    lines = [
        "# Benchmark results",
        "",
        f"{version}, measured {time.strftime('%Y-%m-%d')} on {platform.system()} {platform.machine()} "
        "by [`run.py`](./run.py). Raw data: [`results.json`](./results.json).",
        "",
        "## How much smaller each preset is",
        "",
        "Original tokens divided by output tokens. No token limit, so all presets show the same files.",
        "",
        "| Repository | Version | Files | Original tokens | light | medium | aggressive | ultra |",
        "|:---|:---|---:|---:|---:|---:|---:|---:|",
    ]
    for r in rows:
        ratios = " | ".join(f"{ratio(r, p):.1f}×" for p in PRESETS)
        lines.append(f"| {r['repo']} | {r['ref'][:18]} | {r['files']} | {r['raw_tokens']:,} | {ratios} |")
    medians = " | ".join(f"**{statistics.median(ratio(r, p) for r in rows):.1f}×**" for p in PRESETS)
    lines += [
        f"| **Median** | | | | {medians} |",
        "",
        "## How much of the code can still be found",
        "",
        "Share of function and type names from the original code that still appear in the output.",
        "",
        "| Repository | Names | light | medium | aggressive | ultra |",
        "|:---|---:|---:|---:|---:|---:|",
    ]
    for r in rows:
        kept = " | ".join(percent(r["presets"][p]["names_kept"]) for p in PRESETS)
        lines.append(f"| {r['repo']} | {r['names']:,} | {kept} |")
    lines += [
        "",
        f"## Default run: at most {BUDGET:,} tokens",
        "",
        "`repomd <folder>` without options. The most important files get the most detail.",
        "",
        "| Repository | Files shown | Of those in full | Output tokens | Time |",
        "|:---|---:|---:|---:|---:|",
    ]
    for r in rows:
        b = r["budget"]
        lines.append(f"| {r['repo']} | {b['files']} of {r['files']} | {b['complete']} | {b['tokens']:,} | {b['seconds']:.2f} s |")
    lines += [
        "",
        "## Method",
        "",
        "- Every repository is fetched at the version in the table and processed by the release binary.",
        "- Tokens are counted with `tiktoken` (`cl100k_base`) in the file repomd wrote. The script stops if that differs from the number repomd reports.",
        "- \"Original tokens\" counts only the files that appear in the output. Tests (including Rust test modules inside a file), lock files, binaries and vendored code are left out on both sides, so leaving them out does not improve the ratio.",
        "- Names are collected with a separate regular expression, not with repomd's own parser.",
        f"- Time is the median of {TIMED_RUNS} full runs, including process start.",
        "- Other models use other tokenizers, so their absolute counts differ.",
        "",
    ]
    return "\n".join(lines)


def main():
    binary = str(Path(sys.argv[1]).resolve())
    version = subprocess.run([binary, "--version"], capture_output=True, text=True, check=True).stdout.strip()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as work:
        folders = [Path(work) / str(i) for i in range(len(REPOS))]
        with ThreadPoolExecutor(4) as pool:
            list(pool.map(lambda x: clone(x[0][0], x[0][1], x[1] / "source"), zip(REPOS, folders)))
        # One at a time, so the timings do not disturb each other.
        rows = [measure(binary, *repo, folder) for repo, folder in zip(REPOS, folders)]
    (HERE / "results.json").write_text(json.dumps({"version": version, "rows": rows}, indent=2) + "\n", encoding="utf-8")
    text = report(rows, version)
    (HERE / "RESULTS.md").write_text(text, encoding="utf-8")
    sys.stdout.reconfigure(encoding="utf-8")
    print(text)


if __name__ == "__main__":
    main()
