---
name: healthcare-application-patterns
description: Comprehensive patterns for healthcare application development — EMR/EHR workflows, CDSS (clinical decision support), patient safety evaluation, PHI/PII compliance, and HIPAA-specific guardrails.
---

# Healthcare Application Patterns

Comprehensive patterns for building healthcare applications that prioritize patient safety, clinical accuracy, and regulatory compliance.

## When to Use

- Building EMR/EHR systems with clinical encounter workflows
- Implementing CDSS (Clinical Decision Support) — drug interactions, dose validation, clinical scoring
- Setting up patient safety evaluation harnesses for deployment gates
- Ensuring PHI/PII compliance (HIPAA, DISHA, GDPR)
- Designing healthcare-accessible UIs with patient safety constraints

## Table of Contents

1. [EMR/EHR Development Patterns](#emrehr-development-patterns)
2. [CDSS Development Patterns](#cdss-development-patterns)
3. [PHI/PII Compliance](#phipii-compliance)
4. [HIPAA-Specific Guardrails](#hipaa-specific-guardrails)
5. [Patient Safety Evaluation Harness](#patient-safety-evaluation-harness)

---

## EMR/EHR Development Patterns

### Patient Safety First
Every design decision evaluated against: "Could this harm a patient?"
- Drug interactions MUST alert, not silently pass
- Critical interactions BLOCK prescribing (override requires documented reason)
- Abnormal lab values MUST be visually flagged
- No clinical data modification without audit trail

### Single-Page Encounter Flow
```
Patient Header (sticky)
  Encounter Flow (vertical scroll):
    1. Chief Complaint (structured templates + free text)
    2. History of Present Illness
    3. Physical Examination
    4. Vitals (auto-trigger clinical scoring)
    5. Diagnosis (ICD-10/SNOMED search)
    6. Medications (drug DB + interaction check)
    7. Investigations (lab/radiology orders)
    8. Plan & Follow-up
    9. Sign / Lock / Print
```

### Locked Encounter Pattern
Once signed, no edits — only addendum (linked separate record). Both appear in timeline with audit trail.

### Accessibility for Healthcare
- 4.5:1 minimum contrast (WCAG AA) — clinicians work in varied lighting
- Large touch targets (44x44px) — for gloved/rushed interaction
- No color-only indicators — always pair color with text/icon
- No auto-dismissing toasts for clinical alerts

---

## CDSS Development Patterns

CDSS is a **pure function library with zero side effects**: input clinical data, output alerts.

### Drug Interaction Checking
```typescript
function checkInteractions(
  newDrug: string, currentMeds: string[], allergies: string[]
): InteractionAlert[] { ... }
```
Interaction pairs must be **bidirectional**. Critical interactions block prescribing.

### Dose Validation
```typescript
function validateDose(drug, dose, route, weight?, age?, renalFunction?): DoseValidationResult
```
SAFETY: if rules require weight but weight is missing, BLOCK (not pass).

### Clinical Scoring (NEWS2)
```typescript
function calculateNEWS2(vitals: NEWS2Input): NEWS2Result  // 0-20 score, risk level, escalation
```

### Alert Severity
| Severity | UI Behavior |
|----------|-------------|
| Critical | Block action. Non-dismissable modal. Must document override. |
| Major | Warning banner. Must acknowledge. |
| Minor | Info note. Awareness only. |

### Testing CDSS
Zero tolerance for false negatives. Every interaction pair tested bidirectionally. 100% pass required.

---

## PHI/PII Compliance

### Data Classification
**PHI**: patient name, DOB, address, phone, email, national IDs, diagnoses, medications, lab results, insurance details — anything identifying + health-related.
**PII (non-patient)**: clinician/staff details, fee payouts, employee salary.

### Access Control: Row-Level Security
```sql
ALTER TABLE patients ENABLE ROW LEVEL SECURITY;
CREATE POLICY "staff_read_own_facility" ON patients FOR SELECT
  USING (facility_id IN (SELECT facility_id FROM staff_assignments WHERE user_id = auth.uid()));
```

### Audit Trail
Every PHI access logged with: timestamp, user_id, patient_id, action, resource_id, ip_address.

### Common Leak Vectors (NEVER do these)
- PHI in error messages or stack traces (log server-side with opaque IDs)
- PHI in console.log / console.error
- PHI in URL parameters (use opaque UUIDs only)
- PHI in browser localStorage/sessionStorage
- Service_role key in client code

---

## HIPAA-Specific Guardrails

Use when task is explicitly framed around HIPAA, PHI, covered entities, or BAAs.

- Never place PHI in logs, analytics events, crash reports, prompts, or client-visible error strings
- Never expose PHI in URLs, browser storage, or copied example payloads
- Require authenticated access, scoped authorization, and audit trails for all PHI reads/writes
- Treat third-party SaaS, LLM providers, and support tooling as blocked-by-default until BAA is in place
- Follow minimum necessary access principle
- Prefer opaque internal IDs over identifiers

---

## Patient Safety Evaluation Harness

Automated verification for healthcare deployments. Five test categories with gated thresholds.

### CRITICAL Gates (100% required — BLOCK on failure)
1. **CDSS Accuracy** — all interaction pairs, dose rules, clinical scoring
2. **PHI Exposure** — API errors, console output, URL params, browser storage, cross-facility isolation
3. **Data Integrity** — locked encounters, audit trails, cascade deletes, concurrent edits

### HIGH Gates (95%+ required)
4. **Clinical Workflow** — end-to-end encounter flows, template rendering, medication sets
5. **Integration Compliance** — HL7/FHIR parsing, lab result mapping, malformed message handling

### CI Integration
```yaml
jobs:
  safety-gate:
    steps:
      - run: npx jest --testPathPattern='tests/cdss' --bail --ci --coverage
      - run: npx jest --testPathPattern='tests/security/phi' --bail --ci
      - run: npx jest --testPathPattern='tests/data-integrity' --bail --ci
      - run: (threshold check for clinical and integration)
```

Anti-patterns: skipping CDSS tests, CRITICAL thresholds below 100%, mocking the CDSS engine in integration tests.
