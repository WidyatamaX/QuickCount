# Claude Project Instructions

All Claude and Anthropic AI models, agents, and CLI tools operating in this repository must strictly adhere to the authoritative Contributor & Agent Policy defined in [AGENTS.md](./AGENTS.md).

## Mandatory Rules Summary

1. **Single Human Contributor Only**:
   - The only authorized author, committer, and contributor is the human repository owner configured in local `git config user.name` and `git config user.email`.
   - All AI/bot identities are strictly forbidden from being listed as authors, committers, or contributors.

2. **Strict Git Commit & History Rules**:
   - Never add `Co-authored-by:`, `Signed-off-by:`, or any AI attribution trailer.
   - Never use `--author` pointing to AI/bot identities. Never modify `user.name` or `user.email`.
   - Never mention AI model names, agents, or bot references in commit messages, PR descriptions, README, AUTHORS, CONTRIBUTORS, or package metadata.

3. **Commit Verification**:
   - Do not execute `git commit` unless explicitly requested by the human owner.
   - When asked to commit, verify that commit messages are 100% clean of AI attribution and trailers.

For full, unabridged rules, read [AGENTS.md](./AGENTS.md).
