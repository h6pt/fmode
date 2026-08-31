# fmode

Report and normalize POSIX file permission bits. Pass an octal mode and get
back the canonical octal form, the nine character symbolic string and any
setuid, setgid or sticky bits. `--check` compares the effective mode with an
expected value and fails when the two disagree.

## Quick start

```sh
cargo run -- 0755
cargo run -- 4755 --check 4755
cargo run -- 0666 --umask 022 --check 644
```

## Flags

| Flag | Argument | Meaning |
| --- | --- | --- |
| `<mode>` | octal string | Mode to inspect; accepts `755`, `0755` and `0o755`. |
| `--umask <mask>` | octal string | Clear these bits before reporting. |
| `--check <mode>` | octal string | Compare the effective mode with this value. |
| `--help` | none | Print the usage block and exit 0. |

Digits outside `0-7` and values above `0o7777` are rejected.

## Output

A run prints one report line, plus a confirmation line when `--check` passes.

```text
$ cargo run -- 0755 --umask 022 --check 755
mode 755 symbolic rwxr-xr-x special none
check ok
```

A failed check goes to stderr:

```text
$ cargo run -- 0666 --check 644
fmode: expected 0o644 but found 0o666
```

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Report printed, check passed or not requested. |
| 2 | Bad argument, unparsable mode, or failed check. |

## Tests

```sh
cargo test
```

Unit tests sit beside the modules and cover parsing, masking and symbolic
rendering.
