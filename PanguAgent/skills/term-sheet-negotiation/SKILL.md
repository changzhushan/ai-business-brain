---
name: term-sheet-negotiation
description: Comprehensive guide to term sheet clauses, valuation mechanics, cap table modeling, and negotiation strategy for founders raising venture capital. Covers SAFE, priced round, and convertible note instruments.
origin: custom
---

# Term Sheet Negotiation

Parse, model, and negotiate term sheets. Know what each clause means in practice, which ones are standard, which ones are traps, and how to trade concessions without giving up control.

## When to Activate

- reviewing a term sheet from an investor
- comparing multiple term sheets side by side
- modeling cap table dilution across scenarios
- preparing for term sheet negotiation calls
- evaluating a SAFE / convertible note conversion

## Core Framework

### The Three Layers of a Term Sheet

| Layer | What It Controls | Founder Leverage |
|-------|-----------------|-----------------|
| **Economics** | Valuation, option pool, liquidation preference, participation | Market comps, competitive tension |
| **Control** | Board seats, protective provisions, drag-along, information rights | Strong signals from other investors |
| **Employment/Commitment** | Vesting, founder shares, ROFR | Founder commitment level |

**Key insight:** Control terms are harder to fix later than economics. A dilution difference of 2–3% matters less than a board structure that lets investors block your next round.

## Key Clauses — What They Actually Mean

### 1. Valuation

| Term | What It Is | Typical Range |
|------|-----------|---------------|
| Pre-money valuation | Value of company before the investment | Seed: $8M–$20M; Series A: $20M–$60M |
| Post-money valuation | Pre-money + investment amount | Defines the "pie" |
| Price per share | Pre / (fully diluted shares) | A function of the above |

**Watch out:** "Pre-money with option pool" — the option pool is deducted from pre-money, effectively increasing founder dilution. A $15M pre with 10% option pool is really $13.5M pre + $1.5M pool.

**Negotiation lever:** Ask for "post-money valuation" as the anchor, not pre-money. Post-money is simpler: you're raising $5M at a $25M post = founder owns 80% ($20M). Option pool comes out of everyone pro rata.

### 2. Option Pool

| Trap | Effect |
|------|--------|
| Pool sized before investment | Dilutes founders only |
| Pool sized after investment | Dilutes all shareholders pro rata (much better) |
| Pool size too large | Unnecessary dilution if you won't hire that fast |
| Pool size too small | Need to expand earlier, triggers new vote |

**Negotiation:** Push for the option pool to be created **after** the round closes (post-money pool), and benchmark against actual headcount plan. Typical: 10–15% at Series A, but right-size to your actual 18-month hiring plan.

### 3. Liquidation Preference

| Preference | Meaning | Founder Impact |
|-----------|---------|----------------|
| **1x non-participating** (standard) | Investor gets their money back first, rest splits pro rata | Good for founders — aligned incentives |
| **1x participating** | Investor gets money back AND shares in the remainder | Bad — double-dip |
| **2x+ participating** | Investor gets 2x their money AND shares | Toxic — don't sign |

**Negotiation:** 1x non-participating is market standard. If they push for participation, cap it (e.g., "participating up to 2x total return").

### 4. Board Composition

| Structure | Founder Control |
|----------|-----------------|
| Founder majority (2F + 1I) | Strong founder control |
| Split (2F + 2I + 1 independent) | Balanced — best for most companies |
| Investor majority (1F + 2I) | Investors control key decisions |
| No independent seat | More tension, faster decisions |

**Red line:** Never give investors board majority at seed or Series A unless you're already in trouble.

### 5. Protective Provisions

Standard protective provisions (veto rights):

- Change charter or authorized shares
- Sell the company
- Incur debt > X
- Issue new shares with senior rights
- Change line of business
- Hire/fire CEO

**Negotiation:** 
- Keep the list short at seed/Series A
- Set thresholds with reason (e.g., debt > $500K requires approval; anything below doesn't)
- Sunset provisions after certain milestones (revenue threshold, IPO)

### 6. Pro Rata Rights

The right to invest in future rounds to maintain ownership percentage.

**Issue:** Pro rata rights from multiple seed investors can crowd out new lead investors at Series A.

**Negotiation:** 
- Limit pro rata rights to investors who hold > 3–5%
- Option: "super pro rata" — you can invest up to X% of the next round, not just maintain your % 

### 7. Anti-Dilution

| Type | Formula | Founder Impact |
|------|---------|----------------|
| **Weighted average** (standard) | Adjusts price based on new round price and amount | Reasonable — market-based adjustment |
| **Full ratchet** (avoid) | Adjusts to the lowest future issue price | Punitive — don't accept |

Always weighted average. Full ratchet destroys founder incentives.

### 8. Drag-Along

If > X% of shareholders (including board) approve a sale, all shareholders must sell.

**Negotiation:** 
- Threshold at 66%–75% (not 50%)
- Minimum price floor (e.g., no sale below invested capital)
- Minimum consideration type (cash, not stock in a private company)

### 9. Information Rights

What you send investors and how often:
- Monthly/quarterly financials
- Annual budget
- Annual audited financials (post-Series A)
- Right to inspect books

**Negotiation:** Push for quarterly instead of monthly in early stage. Too much reporting = too much noise.

### 10. No-Shop / Exclusivity

You agree not to talk to other investors for 30–60 days while they complete diligence.

**Negotiation:** 
- 30 days max at seed, 45 at Series A
- Include "fiduciary out" if a better offer appears
- "Don't ask for this until you're ready to wire money"

## Instrument Comparison

| Aspect | SAFE | Convertible Note | Priced Round |
|--------|------|-----------------|--------------|
| Valuation cap | Yes | Yes | No (price set) |
| Discount | Often 15–20% | Usually 15–25% | N/A |
| Interest | None | 2–6% annually | N/A |
| Maturity | None | 12–24 months | N/A |
| Board seats | No | No | Yes |
| Legal cost | Low | Medium | High |
| Down round protection | Implicit (cap) | Explicit (valuation floor) | Price adjusts |

**When to use:**
- **SAFE:** Pre-seed/seed with clear next-round path. Fast, cheap, founder-friendly.
- **Convertible note:** Bridge round, or when you want maturity date as forcing function.
- **Priced round:** Series A+, when you need a clean cap table and board structure.

## Cap Table Modeling

### Before the round

| Shareholder | Shares | % |
|-------------|--------|---|
| Founders | 8,000,000 | 80% |
| Option pool | 2,000,000 | 20% |
| **Total** | **10,000,000** | **100%** |

### After $5M investment at $20M pre, $25M post

| Shareholder | Shares | % |
|-------------|--------|---|
| Founders | 8,000,000 | 64% |
| Option pool | 2,000,000 | 16% |
| Investors ($5M ÷ $2.50/share) | 2,500,000 | 20% |
| **Total** | **12,500,000** | **100%** |

### Dirty math check
- The investor owns 20% ($5M ÷ $25M post = ✅)
- Founders went from 80% → 64% (20% dilution, check)

**Always model:**
1. Current round dilution
2. Next round dilution (assume similar mechanics)
3. Option pool dilution over 18 months
4. "Down round" scenario — what happens to everyone

## Negotiation Playbook

### Before the meeting

1. Model 3 scenarios: base, best, and worst term outcomes
2. Know your BATNA (best alternative): other term sheets, strong metrics, or willingness to delay
3. Rank your priorities: board control > valuation > liquidation pref > pro rata > info rights

### During the meeting

- **Don't negotiate against yourself.** Let them make the first structural proposal.
- **Trade, don't concede.** If they want participation, ask for a higher valuation or smaller pool in return.
- **Use competitive tension.** "Another investor offered better terms on X — if you can match Y, we can close."
- **Focus on the 3–5 things that matter long-term.** Board seats, liquidation preference, and anti-dilution matter for years. Option pool size matters for 12 months.

### Common trades

| They Want | You Counter With |
|-----------|-----------------|
| 1.5x participating | 1x non-participating + higher cap |
| Option pool pre-money | Pool post-money + rightsize to hiring plan |
| Board majority | 2F:2I:1 independent |
| 60-day no-shop | 30 days, with fiduciary out |
| Full ratchet anti-dil | Weighted average + broad-based |

## Red Lines

**Do not sign a term sheet with:**
- Full ratchet anti-dilution
- > 1x participating liquidation preference
- Investor board majority at seed
- Personal liability for founders
- ROFR on founder share sales that lasts beyond 90 days post-IPO
- Covenants that require founder personal guarantees

## When to Walk Away

- Trust is damaged before the money arrives
- Terms that make the next round impossible (anti-dilution, too much control)
- Partner behavior during negotiation signals future boardroom behavior
- They want a "personal guarantee" or founder loan

The term sheet is the courtship. If the courtship is ugly, the marriage won't be better.

## Quality Gate

Before signing:
- [ ] Every clause modeled on the cap table (show me the math)
- [ ] Red lines checked: no full ratchet, no >1x participating, no investor board majority
- [ ] Option pool sized to actual hiring plan, not a round number
- [ ] Pro rata rights limited to > 3% holders
- [ ] No-shop ≤ 30–45 days
- [ ] Founder vesting is standard (4yr/1yr cliff) with acceleration on change of control
- [ ] Counsel has reviewed every page
