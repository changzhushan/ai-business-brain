---
name: kb-search
description: Search the knowledge base for skills, tools, and project references. Use when the user asks about installed skills, wants to find documentation, or needs project references.
---

# Knowledge Base Search

When the user asks to search the knowledge base:

1. **List all available notes**:
   ```bash
   Get-ChildItem "E:\Business woark\Ai business brain\notes" -Filter "*.md" -Name
   ```

2. **Search by keyword**:
   ```bash
   Get-ChildItem "E:\Business woark\Ai business brain\notes" -Filter "*.md" | Select-String -Pattern "关键词" -List
   ```

3. **Read the relevant note** and provide the answer.

4. **If nothing found**, suggest searching external channels (Skills.sh, ClawHub, etc.) using the skill-auto-install.ps1 script.
