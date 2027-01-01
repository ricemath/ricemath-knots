# Blood compiler fault record

This file records Blood compiler faults found by this port for the Blood developers.
Each suspected fault gets a separate section with the information below.

## Section checklist

- Smallest complete reproducer in a Blood code block.
- Complete package.blood in a code block.
- Exact commands, including offline flags and memory limit.
- Output of blood --version.
- Operating system and version, and processor architecture.
- Expected output.
- Actual output with full diagnostic messages.
- Workaround.
- Useful notes about attempts and input sizes.

No suspected compiler faults have been confirmed by this port yet.

## Language limitation: text fields cannot be Copy

Rust's error stores static string references and derives Copy. Blood 0.0.25 has
owned str fields and refuses Copy for them. This is a documented language limit,
not a suspected compiler fault. No function is omitted; callers clone the error
when ownership requires it. A static borrowed text type would permit closer parity.

Minimal demonstration (keep this failing file outside the workspace):

```blood
namespace demo
@derive(Copy)
pub enum Error { NoValue { reason: str } }
```

```blood
Package { name: "demo", caps: [] }
```

With the memory limit and offline environment from this task, blood check refuses
the definition with invalid_copy: field `reason` holds text, which never copies.
The working equivalent is:

```blood
namespace demo
@derive(Eq, Show)
pub enum Error { NoValue { reason: str } }
pub fn main() {
    let original = Error.NoValue { reason: "r" }
    let copy = original.clone()
    let _ = copy
}
```
