# Contributor & Agent Policy (AGENTS.md)

This repository strictly enforces a **Single Human Contributor Only** policy. All AI models, coding agents, automated CLI tools, and bots operating in this workspace must unconditionally obey the rules defined below.

---

## 1. Single Human Contributor Only

1. **Exclusive Human Identity**: The only legitimate author, committer, and contributor to this repository is the human project owner, exactly as configured in the local Git configuration:
   - Name: `git config user.name`
   - Email: `git config user.email`
2. **Absolute Bot Prohibition**: All AI systems, AI models, coding assistants, coding agents, automated CLIs, and bots (including but not limited to GitHub Copilot, `copilot-swe-agent`, Claude, Codex, Gemini, OpenAI, Anthropic, or any other bot/agent) are **strictly forbidden** from registering as contributors, authors, or committers.

---

## 2. Strict Git Commit & History Rules

1. **No AI/Bot Trailers or Attribution**:
   - **NEVER** add `Co-authored-by:`, `Signed-off-by:`, `Authored-by:`, or any other attribution trailer that references AI assistants, agents, or bots.
   - **NEVER** add trailers such as `Co-authored-by: Copilot <...>`, `Co-authored-by: Claude <...>`, `Co-authored-by: OpenCode <...>`, or any `[bot]` identity.
2. **No Author Flag Override or Config Tampering**:
   - **NEVER** use `git commit --author="..."` with an AI, agent, or bot identity.
   - **NEVER** modify or overwrite local `git config user.name` or `git config user.email` to represent an AI, agent, or bot.
3. **No Metadata Contamination**:
   - **NEVER** mention AI model names, agent names, or bot references in commit messages, PR titles/descriptions, `README.md`, `AUTHORS`, `CONTRIBUTORS`, `package.json`, or any other repository metadata.
   - All commits and PRs must read as purely human-authored work.

---

## 3. Commit Verification Policy

1. **Explicit Request Requirement**:
   - Agents must **NEVER** automatically run `git commit` unless the human owner explicitly and unambiguously requests a commit.
   - When in doubt, or when not explicitly requested, leave changes unstaged or uncommitted for the human owner to review and commit manually.
2. **Pre-Commit Verification**:
   - Before executing any `git commit` requested by the human owner, the agent must verify:
     - The commit message is **100% clean** of AI/bot trailers, bot names, or AI attribution tags.
     - The author and committer identity remains solely the human owner's local Git identity (`git config user.name` / `git config user.email`).
   - If a proposed commit message contains any prohibited AI/bot attribution, abort immediately and clean it.

---

## 4. Hard Guardrail (Local Git Hook)

A local Git hook is installed at `.git/hooks/commit-msg` as an automated gatekeeper. It automatically rejects any commit message that contains:
- `Co-authored-by:` lines
- Bot/AI references (such as `[bot]`, `copilot`, `swe-agent`, `claude`, `codex`, `anthropic`, `openai`, `gemini`)

The hook ensures that local human commits configured via `git config` pass through while any accidental or automated AI attribution is blocked at the gate.
