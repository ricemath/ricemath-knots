# pyrmathknots wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel is a `cp311-abi3` wheel.
It works with Python 3.11 and later.

| Operating system | CPU | Runner | Wheel platform tag | Python tag |
| --- | --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux`, x86_64 | abi3 (`cp311-abi3`) |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux`, aarch64 | abi3 (`cp311-abi3`) |
| macOS | x86_64 | `macos-15-intel` | `macosx`, x86_64 | abi3 (`cp311-abi3`) |
| macOS | arm64 | `macos-15` | `macosx`, arm64 | abi3 (`cp311-abi3`) |
| Windows | amd64 | `windows-2022` | `win_amd64` | abi3 (`cp311-abi3`) |

The workflow sets `manylinux: auto` for maturin-action.
The workflow builds no musllinux wheel.
The workflow builds no source distribution.

## Minimum system versions

The workflow sets no minimum glibc version, no minimum macOS version and no minimum Windows version.
The tool maturin-action chooses the `manylinux` and `macosx` version in the tag.

## What is inside a wheel

A wheel for the version 0.1.1 holds these parts:

- `pyrmathknots/_native_pyo3.abi3.so`: the compiled pyo3 module (the file name in the Linux wheel).
- The ctypes layer: `_native.py`, `_functions.py`, `_errors.py` and `_types.py`.
- `pyrmathknots/__init__.py`.
- `pyrmathknots/__init__.pyi`: the type stubs.
- `pyrmathknots/py.typed`: the marker for typed packages.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`, and the metadata, in the `dist-info` folder.

The compiled module is `_native_pyo3.pyd` in the Windows wheel.
The wheel holds no C library.
The package uses the compiled module when it imports.
It uses the ctypes layer only when the compiled module does not import.
The ctypes layer then needs a C library that you build yourself.
Read [the install guide](python-install.md) for the steps.

## Runtime dependencies

The wheel has no runtime dependency.
The `dependencies` list of `python/pyproject.toml` is empty.

## How the workflow checks a wheel

For each platform, the workflow builds the wheel with maturin-action.
Then it installs the wheel and runs `test_replay.py` against the installed wheel.
The test uses the layer `pyrmathknots._native_pyo3`.
The wheels are uploaded as workflow artifacts with the name `wheels-<platform>`.

## How the workflow runs

The workflow `wheels.yml` runs when a tag that starts with `v` is pushed.
It also runs when a person starts it by hand (`workflow_dispatch`).
The workflow has the permission `contents: read` and uses no secret.
It has no publish step.
The wheel version comes from the `version` field of `python/pyproject.toml`.

Read [the install guide](python-install.md) to build a wheel from source.
