# Releasing the Python package pyrmathknots

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI when a
tag `py-v<version>` is pushed. A merge or a push to a branch uploads nothing. No token or secret is used:
PyPI trusted publishing lets the workflow upload.

## Version

The Python package version follows the crate version: `version` in `python/pyproject.toml` equals `version`
in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release is 0.1.1 and
its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in the root `Cargo.toml` and in `python/pyproject.toml` (the tag must match them).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `git tag py-v0.1.1` then `git push origin py-v0.1.1`.
4. The `wheels` jobs build the wheels; the `publish` job checks the version against the tag and uploads them.

## Trusted publisher (set up once, before the first tag)

The PyPI project `pyrmathknots` must have a trusted publisher with these fields:

- PyPI project: `pyrmathknots`
- Owner: `ricemath`
- Repository: `ricemath-knots`
- Workflow: `wheels.yml`
- Environment: `pypi`
