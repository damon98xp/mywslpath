# mywslpath

Batch Windows-to-WSL path translator. Unlike the system `wslpath` which only handles one path at a time, `mywslpath` accepts multiple paths in a single invocation.

## Usage

```bash
mywslpath <windows-path> [windows-path ...]
```

## Examples

```bash
# Single path
$ mywslpath 'C:\Program Files'
/mnt/c/Program Files

# Multiple paths at once
$ mywslpath 'C:\Program Files' 'D:\Files' 'E:\Data\file.txt'
/mnt/c/Program Files
/mnt/d/Files
/mnt/e/Data/file.txt

# UNC paths
$ mywslpath '\\server\share\docs'
/mnt/server/share/docs

# Unix paths pass through unchanged
$ mywslpath /mnt/c/foo
/mnt/c/foo
```

## Supported Path Formats

| Input | Output |
|---|---|
| `C:\Program Files` | `/mnt/c/Program Files` |
| `D:\` | `/mnt/d` |
| `\\server\share` | `/mnt/server/share` |
| `/already/unix` | `/already/unix` |

## Build

```bash
cargo build --release
```

Binary is at `target/release/mywslpath`.
