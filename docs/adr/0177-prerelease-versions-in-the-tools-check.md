# 0177 – Prerelease versions in the check of the tools

Status: accepted (decision of Anton of 2026-12-04, card on issue #379, option "extend the version type")

## Context

`global.json` has `allowPrerelease` next to `rollForward`. The check of the tools (ADR 0033, `docs/tools-check.md`) did not model it: `ToolVersion` held three numbers and dropped everything after them, so `9.0.100-preview.1` equalled `9.0.100`. The product owner decided on 2026-12-04 to extend the version type instead of keeping the documented limit.

## Decision

1. **`ToolVersion` gets an optional prerelease part**: a stage and a number (`-preview.2`, `-rc.1`, `-alpha`). The stages and their order are `alpha`, `beta`, `preview`, `rc` (`PRERELEASE_STAGES`); a prerelease is older than the release with the same numbers, the order inside is by stage, then number. Any other suffix (`17-ea` of the JDK, build ids) is not read as a prerelease and is ignored as before, so no existing version changes its meaning. The type stays `Copy`.
2. **The pack names the flag**: `allow_prerelease = { path, default }` inside `roll_forward` of a requirement (C#: `["sdk", "allowPrerelease"]`, default `true`, the behaviour of the .NET SDK without the key). The reader returns the flag with the version and policy of each file.
3. **Judgement**: a file that sets `allowPrerelease = false` makes a prerelease tool `too_new`, whatever the ceiling is. A release tool is never affected. The flag is per file, like the ceiling: the first file that the tool violates names the finding.
4. **Requirement and minimum**: a pre-release asked for (`9.0.100-rc.1`) raises the minimum like any version, so an older prerelease is `too_old`.

## Consequences

- No new dependency, no new layer; the version type is shared by all packs, but only C# declares the flag.
- Display of versions in findings shows the prerelease part (`8.0.150-preview.2`).
- The limit in `docs/tools-check.md` is replaced by the rule above; other stage names would need a change of `PRERELEASE_STAGES`.
