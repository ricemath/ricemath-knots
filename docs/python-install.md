# Install pyrmathknots

## Install from PyPI

Run this command:

```sh
pip install pyrmathknots
```

The package needs Python 3.11 or later.
The package has no runtime dependency.
Each wheel uses the stable ABI of Python 3.11 (`abi3`).
The wheel tag is `cp311-abi3`.
One wheel serves all Python versions from 3.11.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathknots
```

On Windows:

```bat
python -m venv .venv
.venv\Scripts\activate
pip install pyrmathknots
```

## Check the installation

This command imports the package and calls two functions:

```sh
python -c "import pyrmathknots as k; print(k.writhe(k.braid_closure(k.BraidWord(2, (1, 1, 1)))))"
```

The command prints `3`.
You can also run this code:

```python
import pyrmathknots as k

knot = k.braid_closure(k.BraidWord(2, (1, 1, 1)))
print(k.knot_determinant(knot))
```

The code prints `3`.
To see the module that the package uses, run this command:

```sh
python -c "import pyrmathknots as k; print(k._impl.__name__)"
```

The command prints `pyrmathknots._native_pyo3` when the package uses the compiled module.

## When no wheel matches your platform

Wheels exist for these platforms:

- Linux x86_64 and Linux aarch64
- macOS x86_64 and macOS arm64
- Windows amd64

See [the wheel notes](python-wheels.md) for the tags.
For other platforms, no wheel exists.
Build a wheel from the source of the repository.

### Build from source

1. Install Rust with `rustup`.
   The file `rust-toolchain.toml` selects the `stable` channel.
2. Install Python 3.11 or later and maturin (`pip install maturin`).
3. Get the repository: `https://github.com/ricemath/ricemath-knots`.
4. Run this command in the root of the repository:

```sh
(cd python && maturin build --release --offline --locked --out ../target/wheels)
```

This command is the wheel build command of `tools/gate.sh`.
The `--offline` option needs the Cargo packages in the local cache.
Remove `--offline` to let Cargo download them.

Then install the wheel:

```sh
pip install target/wheels/pyrmathknots-*.whl
```

### Use a self-built C library

The wheel has no C library.
The package uses the C library only when the compiled module does not import.
Build the C library in the root of the repository:

```sh
cargo build --release -p ricemath-knots-capi
```

The command writes `target/release/libricemath_knots_capi.so`.
On macOS the file is `libricemath_knots_capi.dylib`.
On Windows the file is `ricemath_knots_capi.dll`.

Set the environment variable `RICEMATH_KNOTS_LIB` to the path of this file.
Set it before you import the package.

```sh
RICEMATH_KNOTS_LIB="$PWD/target/release/libricemath_knots_capi.so" python3 -c "import pyrmathknots"
```

If the variable is set, the package tries only that path.
If the variable is not set, the package tries these paths in this order:

1. The `_lib/` folder of the installed package, when the folder holds the library.
2. The folder `target/release/` of the repository.

### Error when no library is found

If the package finds no library, it raises `LibraryNotFoundError`.
`LibraryNotFoundError` is a subclass of `OSError`.
The message has this form:

```text
RICEMATH_KNOTS_LIB=None; wheel library=<path>; repository library=<path>: <system error>
```

Build the C library and set `RICEMATH_KNOTS_LIB` to its path.

## Uninstall

```sh
pip uninstall pyrmathknots
```

Read [the notes for Python users](python-notes.md) for the points that are special to Python.
