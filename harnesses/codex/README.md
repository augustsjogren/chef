# Codex CLI

| Kind | This repo | Typical load path |
|------|-----------|-------------------|
| Skill | `skills/<name>/` | `~/.codex/skills/<name>/` |

`chef serve link codex-user` (or `chef serve sync`) symlinks each kitchen
skill into `~/.codex/skills/`. Codex keeps its bundled skills in
`~/.codex/skills/.system/`; chef leaves that folder alone.

Restart Codex after linking new skills.
