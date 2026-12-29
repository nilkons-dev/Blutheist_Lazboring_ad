# Master prompt for the next Claude (UI v2 port)

You are continuing work on **Lazboring** (Rust + Slint Android app). The user writes Bengali: reply briefly in
Bengali, no code in chat. They will give you the original `Lazboring-v1.0.0-Final.zip` and the latest work zip.
**Work on the latest work zip**; the original is only for comparing behaviour.

## The user's request (27 Dec 2026)
Replace the old UI with the approved preview `docs/ui-v2/preview.html`: the app must look and animate **exactly**
like it, and keep **every feature the v1.0.0 app has** (real data, not the preview's sample data). Work in phases.
Every delivered zip carries an updated `HANDOFF.md` and this `masterprompt.md`.

## Brand is frozen (user's instruction, overrides the preview)
The app's own **logo, intro (splash) animation and wordmark** must stay exactly as in v1.0.0, both on the splash and
on the login page. The preview's ring logo / "lazboring" text / ring splash must NOT be used. `ui/splash.slint` is
untouched; keep it that way. Everything else is redesigned.

## Rules
1. Read the top section of `HANDOFF.md` first: it says which phase is done and what is next.
2. `preview.html` is the visual spec (open it with Playwright at 390x844 and compare with app screenshots).
3. Where the preview is simpler than the app (extra fields, warnings, validation, diagnostics), keep the app's
   feature and style it in the new look.
4. Do not change tracking/counting logic in `crates/core` or `platform/`.
5. Verify after each phase: `cargo test --locked` (145 core, 4 virtual walker, 1 freeze test must pass) and
   screenshots: `LAZBORING_DATA=/tmp/lz cargo run -p lazboring --example shot -- out_dir` (writes raw RGBA 390x844;
   convert with Pillow).
6. After each phase: update HANDOFF.md, zip the project (without `target/` and `.git/`), send it.

## Current state (29 Dec 2026)
The user approved a newer design: `docs/ui-v3/preview.html`. It replaces ui-v2 as the visual spec. See the top of
`HANDOFF.md` for the phase list. Also run the `gestures` example before sending UI changes.
Phases 1-5 are done; next is Phase 6 (bottom sheets, sub-pages).
