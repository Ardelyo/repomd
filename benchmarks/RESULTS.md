# Benchmark results

repomd 1.7.0, measured 2026-12-31 on Linux x86_64 by [`run.py`](./run.py). Raw data: [`results.json`](./results.json).

## How much smaller each preset is

Original tokens divided by output tokens. No token limit, so all presets show the same files.

| Repository | Version | Files | Original tokens | light | medium | aggressive | ultra |
|:---|:---|---:|---:|---:|---:|---:|---:|
| Ardelyo/fakewriter | 4b0ea9b1b3e3907564 | 23 | 35,094 | 1.0× | 1.4× | 2.7× | 8.6× |
| Ardelyo/ourcreativity | c509ec898552bccba4 | 218 | 795,168 | 1.9× | 4.4× | 7.0× | 21.8× |
| pallets/flask | 3.0.3 | 166 | 210,245 | 1.0× | 1.2× | 3.3× | 9.8× |
| expressjs/express | 4.19.2 | 113 | 90,909 | 1.0× | 1.1× | 1.6× | 6.2× |
| colinhacks/zod | v3.23.8 | 86 | 189,917 | 1.0× | 1.2× | 1.6× | 5.3× |
| gin-gonic/gin | v1.10.0 | 73 | 102,731 | 1.0× | 1.6× | 2.1× | 7.8× |
| BurntSushi/ripgrep | 14.1.1 | 162 | 708,958 | 1.4× | 2.2× | 3.4× | 11.4× |
| google/gson | gson-parent-2.11.0 | 165 | 228,961 | 1.1× | 1.4× | 2.8× | 7.3× |
| **Median** | | | | **1.0×** | **1.4×** | **2.7×** | **8.2×** |

## How much of the code can still be found

Share of function and type names from the original code that still appear in the output.

| Repository | Names | light | medium | aggressive | ultra |
|:---|---:|---:|---:|---:|---:|
| Ardelyo/fakewriter | 171 | 100% | 100% | 100% | 98% |
| Ardelyo/ourcreativity | 126 | 100% | 97% | 96% | 93% |
| pallets/flask | 338 | 100% | 99% | 95% | 92% |
| expressjs/express | 51 | 100% | 88% | 88% | 82% |
| colinhacks/zod | 239 | 100% | 99% | 99% | 95% |
| gin-gonic/gin | 375 | 100% | 100% | 100% | 100% |
| BurntSushi/ripgrep | 1,193 | 100% | 100% | 100% | 87% |
| google/gson | 163 | 100% | 100% | 100% | 100% |

## Default run: at most 50,000 tokens

`repomd <folder>` without options. The most important files get the most detail.

| Repository | Files shown | Of those in full | Output tokens | Time |
|:---|---:|---:|---:|---:|
| Ardelyo/fakewriter | 23 of 23 | 23 | 35,783 | 0.10 s |
| Ardelyo/ourcreativity | 218 of 218 | 18 | 44,572 | 1.23 s |
| pallets/flask | 166 of 166 | 22 | 44,110 | 0.60 s |
| expressjs/express | 113 of 113 | 58 | 43,962 | 0.31 s |
| colinhacks/zod | 86 of 86 | 23 | 43,744 | 0.65 s |
| gin-gonic/gin | 73 of 73 | 35 | 43,577 | 0.33 s |
| BurntSushi/ripgrep | 102 of 162 | 7 | 44,272 | 1.45 s |
| google/gson | 165 of 165 | 11 | 44,545 | 0.72 s |

## Method

- Every repository is fetched at the version in the table and processed by the release binary.
- Tokens are counted with `tiktoken` (`cl100k_base`) in the file repomd wrote. The script stops if that differs from the number repomd reports.
- "Original tokens" counts only the files that appear in the output. Tests (including Rust test modules inside a file), lock files, binaries and vendored code are left out on both sides, so leaving them out does not improve the ratio.
- Names are collected with a separate regular expression, not with repomd's own parser.
- Time is the median of 3 full runs, including process start.
- Other models use other tokenizers, so their absolute counts differ.
