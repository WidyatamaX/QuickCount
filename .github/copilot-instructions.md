# AI Instructions & Contributor Policy

All AI models, coding assistants, and agents operating in this repository must strictly adhere to the authoritative Contributor & Agent Policy defined in [AGENTS.md](../AGENTS.md).

## Mandatory Rules Summary

1. **Single Human Contributor Only**:
   - The only authorized author, committer, and contributor is the human repository owner configured in local `git config user.name` and `git config user.email`.
   - Never add GitHub Copilot, Copilot SWE Agent, Claude, Codex, Gemini, OpenAI, Anthropic, or any AI/bot identity as author, committer, or contributor.

2. **Strict Git Commit & History Rules**:
   - Never add `Co-authored-by:`, `Signed-off-by:`, or any attribution trailer for AI or bot identities.
   - Never use `--author` pointing to AI/bot identities. Never modify `user.name` or `user.email`.
   - Never mention AI model names, agents, or bot references in commit messages, PR descriptions, README, AUTHORS, CONTRIBUTORS, or package metadata.

3. **Commit Verification**:
   - Do not run `git commit` unless explicitly instructed by the human owner.
   - Always verify commit messages are 100% free from AI/bot attribution before committing.

For full, unabridged rules, read [AGENTS.md](../AGENTS.md).
