---
description: Keep changing facts in documentation tied to their authoritative sources instead of memory, in all documentation and examples the agent writes or revises.
---

## Summary

Changing facts in documentation are drawn from their authoritative sources,
not transcribed from memory.

## Scope

All documentation and all examples the agent writes or revises, whatever file
they live in: READMEs, contributor guides, reference material, doc comments,
examples embedded in any of them. The rule applies continuously — whenever
such text is written or revised — not only when a particular kind of source
file happens to change.

## Guidelines

- Treat a fact that can change as derived from an authoritative source — a
  declaration in code or config, a command's actual output, a published
  standard — never as an independently remembered value.
- Recognise the common derived facts: command output, counts and tallies,
  versions, repository names and URLs, defaults, dependency lists, supported
  targets.
- Prefer linking to the declaration, or explaining how to derive or discover
  the value, over transcribing it. The source stays the one truth; the
  documentation points at it.
- A snapshot that claims current reality — a transcript, a listing, a tally —
  is recomputed from the actual source or command when it is written. Never
  invent output that looks plausible.
- Keep illustration separate from claim: label a hypothetical value as
  hypothetical, and let an ellipsis mark what an abbreviated transcript
  leaves out.
- A fact that cannot be verified is stated as uncertain — which part, and
  why — rather than smoothed into a guess.
- Do not silently replace an independently meaningful value merely because it
  resembles another value in the repository; resemblance is not derivation.

## Exceptions

- Historical records — changelog entries, release notes, decision records —
  describe a past state on purpose: they keep the fact as it was, and their
  date says so.
- A value quoted verbatim with its source named is attribution, not
  transcription from memory: the reader knows where the current truth lives.

## Examples

Good — the source carries the fact:

    Requires Node 18 or later — see the `engines` field in `package.json`.
    Run the test command for the current count.

    $ tool status
    ...                # illustrative; run it for the real output

Bad — memory dressed as fact:

- `Requires Node 18 or later.` — transcribed from recall; the declared range
  may disagree.
- `The suite has 214 tests.` — a tally from some earlier run.
- A command transcript whose output was invented to look plausible.

## Rationale

A transcribed value drifts from its source with no signal: nothing fails, the
documentation just quietly stops being true, and every later reader trusts it.
Derivation moves the check outside the writer — the reader, or the next run,
re-derives the fact instead of trusting recall. That is also the honest limit
of this rule: it cannot promise perfect recall, so it asks for writing that
does not need it. Invented output is the worst case, because plausible is
exactly what a reader cannot tell from real; an honest ellipsis or a named
uncertainty says what is missing.
