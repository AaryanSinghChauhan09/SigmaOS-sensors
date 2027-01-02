# SigmaOS-sensors

sensors(1)-compatible hwmon sensor reader

**Status:** Implemented · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sensors`, `sigmaos-sensors`
- **Depends on:** none declared
- **Test evidence:** `cargo test: hwmon fixture scan + value formatting; verified vs real sensors`
- **Next milestone:** Hardware and runtime integration

## Overview

sensors(1)-compatible hardware monitor reader (lm-sensors style).

Scans `/sys/class/hwmon/hwmonN`: chip names, adapter detection
(ISA/ACPI/PCI/Platform/Virtual via device path resolution), and all
`tempN`/`fanN`/`inN`/`currN`/`powerN`/`energyN` inputs with labels.
Formats millidegree temps, RPM fans, mV rails, mA currents, µW power
in lm-sensors style.

## Usage

```sh
sensors [-u] [-c] [-A] [-j] [-h]
```

`-u` hide fans, `-c` hide currents, `-A` hide adapter lines,
`-j` JSON output.

## Verification

Readings match `sensors` on this host: iwlwifi +46.0°C, coretemp
Package id 0 +44.0°C, battery 16.1V/0.8A.

## License

GPL-3.0-or-later — see LICENSE.

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-sensors)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
