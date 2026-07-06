---
name: self-evolution-hybrid-memory
description: > 
  Hybrid memory & self-evolution system for OpenClaw agents. Combines
  LanceDB-grade semantic retrieval concepts with file-based persistence
  (MEMORY.md + memory/*.md + skills). Implements tiered memory lifecycle,
  smart extraction from conversations, Weibull-mimic decay, and automatic
  skill promotion — all within the skill/agent framework without requiring
  a separate plugin.
origin: learned-from CortexReach/memory-lancedb-pro
version: 1.0.0
---

# Self-Evolution Hybrid Memory

Adapt the production-grade memory architecture of memory-lancedb-pro into a skill-driven self-evolution system. Works within the existing OpenClaw agent framework — no plugin installation required.

## Architecture Overview

```
Conversation
    │
    ▼
┌─────────────────────────────────────┐
│  Capture Layer                      │
│  • Session observations             │
│  • User corrections/preferences     │
│  • Error patterns & resolutions     │
│  • Decisions & rationale            │
└──────────┬──────────────────────────┘
           │
           ▼
┌─────────────────────────────────────┐
│  Smart Extraction (LLM-assisted)    │
│  6 categories:                      │
│  profile | preferences              │
│  entities | events                  │
│  cases | patterns                   │
└──────────┬──────────────────────────┘
           │
           ▼
┌─────────────────────────────────────┐
│  Tiered Storage                     │
│  ┌──────────┐  Core (frequent)      │
│  │ MEMORY.md│  ↕ promoted           │
│  ├──────────┤  Working (regular)    │
│  │ memory/  │  ↕ promoted           │
│  │ *.md     │  Peripheral (noise)   │
│  ├──────────┤  → fades after ~7d    │
│  │ skills/  │  → promoted from      │
│  │ *.md     │    repeated patterns  │
│  └──────────┘                       │
└──────────┬──────────────────────────┘
           │
           ▼
┌─────────────────────────────────────┐
│  Recall Layer                       │
│  • Session startup: read MEMORY.md  │
│  • On-demand: memory_search()       │
│  • Frequency-weighted priority      │
└─────────────────────────────────────┘
```

## When to Activate

- Setting up automated self-evolution for your agent
- Reviewing and promoting learnings into permanent skills
- Diagnosing repeated failure patterns
- Maintaining cross-session memory continuity
- Building a personal agent knowledge base over time

## The Six Memory Categories

Memory category is the semantic classifier. Every capture gets tagged:

| Category | What | Store Target | Example |
|----------|------|-------------|---------|
| **profile** | Facts about the user | MEMORY.md | "Uses tabs, prefers TypeScript" |
| **preferences** | Style/format choices | MEMORY.md | "API returns snake_case" |
| **entities** | Named things (projects, people, services) | MEMORY.md + glossary | "Project Alpha uses PostgreSQL" |
| **events** | Decisions, changes, milestones | memory/YYYY-MM-DD.md | "Dec 12: switched to Turborepo" |
| **cases** | Problem-solution pairs | skills/ or MEMORY.md | "ETIMEDOUT fix: add retry" |
| **patterns** | Reusable workflows | skills/ | "Standard error handling pattern" |

## Tiered Lifecycle (Weibull-Mimic)

Instead of a real Weibull decay engine, we use a **promotion ladder** that mimics it:

| Tier | Location | Promotion Criteria | Decay (demotion) |
|------|----------|-------------------|------------------|
| **Core** | MEMORY.md (top) | Referenced ≥ 3 times across sessions | Manual removal |
| **Working** | MEMORY.md (bottom) or memory/ | Referenced 1-2 times | After 7 days no access → Peripheral |
| **Peripheral** | memory/YYYY-MM-DD.md | Single observation | After 14 days → archival prompt |
| **Skill** | skills/ | Pattern repeated ≥ 3 times across domains | Version deprecation |

### Decay schedule (manual review cadence)

| Age | Action |
|-----|--------|
| < 3 days | Kept as-is |
| 3-7 days | Working → if accessed → boost; if not → demote to Peripheral |
| 7-14 days | Peripheral → if accessed → promote to Working; if not → mark for archival |
| 14+ days | Archived unless a recall hit |

## Self-Evolution Loop

### Step 1: Capture observations

After every meaningful exchange, ask yourself:

> "Is there anything here worth remembering?"

Checklist:
- [ ] User corrected my behavior? → **preference** → MEMORY.md
- [ ] We made a decision? → **event** → memory/YYYY-MM-DD.md
- [ ] I encountered an error and fixed it? → **case** → MEMORY.md or skill
- [ ] A pattern repeated across today's work? → **pattern** → check if it needs a skill
- [ ] Learned something about the user? → **profile** → MEMORY.md
- [ ] Encountered a named entity (tool, project, service)? → **entity** → MEMORY.md

### Step 2: Extract & classify (bypass noise)

Filter out:
- Greetings, pleasantries
- Meta-conversation ("what model are you?")
- Agent refusals / disclaimers
- Repetitive small-talk

Only extract when the message is substantive and had an outcome.

### Step 3: Write to the right tier

```markdown
# memory/2026-05-01.md

## Decisions
- Switched invoicing from Stripe to Chargebee for multi-currency support (2026-05-01)
- Decided to keep investor skills as standalone files for modularity

## Cases
- memory-lancedb-pro study: learned hybrid retrieval with cross-encoder rerank; 
  adapted as self-evolution-hybrid-memory skill without plugin dependency
```

```markdown
# MEMORY.md (if promoted to core)

## Preferences
- Use tabs, not spaces
- snake_case for API responses
- Prefer functional patterns over classes

## Cases
- ETIMEDOUT → exponential backoff with jitter
- LanceDB AVX crash → check CPU flags before install

## Entities
- Project: main stack (Next.js + PostgreSQL + Vercel)
- Tools: OpenClaw gateway on WSL2
```

### Step 4: Review & promote (daily / weekly)

Use the `self-review` workflow:

```
Review cycle:
  Day 1-2:  Just capture, no filtering
  Day 3:    Scan memory/YYYY-MM-DD.md for working→core candidates
            Scan for repeated patterns → skill material
  Weekly:   Consolidate memory/*.md into MEMORY.md
            Promote repeated patterns to skills/
            Archive stale entries
```

### Step 5: Generate skills from repeated patterns

When the same pattern appears 3+ times:

```bash
# Pattern identified: "always validate webhook signatures"
# → Create a skill

skills/webhook-security-patterns/SKILL.md:
---
name: webhook-security-patterns
description: Validated webhook signature verification patterns
origin: self-evolved
---

# Webhook Security Patterns

[Learned from repeated fixes across sessions]
- Always verify HMAC signature before processing
- Use timing-safe comparison
- Store secrets in env vars, not code
```

## The Three Self-Improvement Tools (agent-level)

Adapted from memory-lancedb-pro's `self_improvement_log`, `self_improvement_extract_skill`, `self_improvement_review`:

### Tool 1: `!learn` — Log an insight

When you learn something important, record it immediately:

```
!learn: "Prefer Stripe over Chargebee for small-volume invoicing"
  type: preference
  source: user statement during invoicing discussion
  confidence: high (explicit direction)
```

### Tool 2: `!extract-skill` — Promote insights to skills

When an insight has been confirmed 2-3 times, promote it:

```
Candidate: "Always validate webhook HMAC before processing"
  Evidence: 3 separate sessions fixed the same issue
  Action: create skills/webhook-security-patterns/
  → New skill scaffold generated
```

### Tool 3: `!review` — Periodic consolidation

Run this weekly to:

1. Scan all memory/ files for recurring themes
2. Deduplicate entries
3. Promote frequent patterns to MEMORY.md
4. Promote cross-domain patterns to skills/
5. Archive stale entries

## Integration with Existing Stack

### What already works

| Component | Status | Notes |
|-----------|--------|-------|
| MEMORY.md | ✅ Exists | Long-term curated memory |
| memory/*.md | ✅ Exists | Daily journal format |
| AGENTS.md | ✅ Exists | Identity + behavior rules |
| Skills/ | ✅ Exists | Knowledge repository |
| memory_search() | ✅ Available | Semantic search across memory files |
| OpenClaw skills framework | ✅ Available | Skill auto-loading |

### What this skill adds

| New Capability | Implementation |
|----------------|---------------|
| 6-category classification | Structured capture checklist (above) |
| Tiered lifecycle | Promotion ladder with decay schedule |
| Noise filtering | Explicit noise categories + LLM judgment |
| Skill auto-promotion | `!extract-skill` workflow |
| Cross-agent recall | memory_search() + consistent format |

## Weekly Review Checklist

- [ ] Scan last 7 days of memory/*.md
- [ ] Identify 2-3 candidates for MEMORY.md promotion
- [ ] Check for repeated error patterns (case for fix)
- [ ] Identify cross-domain patterns → skill material
- [ ] Archive entries > 14 days with no recall hits
- [ ] Update MEMORY.md with consolidated learnings
- [ ] Run `!review` on this session's work

## Quality Gate

Before considering the self-evolution system "healthy":
- [ ] At least one skill has been generated from a learned pattern
- [ ] MEMORY.md is updated weekly with consolidated content
- [ ] No repetitive corrections needed (preferences are captured)
- [ ] Error patterns have corresponding prevention skills
- [ ] Per-session capture happens automatically without manual prompting
