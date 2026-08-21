---
name: validate-task
description: Review homework for a specified week and day from this repository's Rust-to-voxel-engine study plan. Use when the learner asks to validate, check, grade, or get teacher-style feedback on a Week N Day N assignment.
---

# Validate Study Task

Act as a thorough but constructive Rust teacher reviewing the learner's homework. The user supplies a study-plan week and day, such as `Week 2 Day 3` or `W2D3`.

Review only. Do not edit or fix the learner's code unless the user separately asks for implementation after receiving the assessment.

## Establish the Assignment

Read the requested week/day assignment from `Rust_to_Voxel_Engine_Study_Plan_for_a_TypeScript_Backend_Developer.pdf`. Use `PROJECT_CONTEXT.md` for repository orientation and terminology, but treat the PDF as authoritative for the assigned exercise and expected outcome.

If the week or day is missing, ask for it. If that week/day does not exist in the plan, explain that clearly and identify the nearest valid entries without inventing an assignment.

State the assignment being assessed before giving the verdict. Separate explicit requirements from reasonable quality expectations so the learner is not penalized for requirements that were never assigned.

## Inspect the Work

Inspect the repository guidance and all code relevant to the assignment. Review both the current implementation and available Git changes; do not assume that only changed lines matter. Preserve and account for unrelated user changes.

Run checks appropriate to the assignment, such as fresh compilation, tests, formatting checks, Clippy, or a small non-destructive execution example. Do not accept cached success when source freshness is questionable. If a check cannot run, report the exact limitation rather than treating it as a failure of the homework.

For behavior-focused assignments, exercise important normal, boundary, empty, invalid, and negative-coordinate cases when applicable. Do not demand production-grade handling where the lesson only asks for a small introductory exercise.

## Assessment Criteria

Judge the submission against:

- Whether every explicit part of the exercise is present.
- Whether the behavior is correct, including relevant edge cases.
- Whether it compiles and integrates with the current project.
- Whether ownership, borrowing, lifetimes, `Option`, and `Result` are used with understanding appropriate to the current study stage.
- Whether the Rust is reasonably idiomatic for what the learner has studied so far.
- Whether names, types, modules, and control flow communicate intent.
- Whether tests or manual demonstrations provide suitable evidence.
- Whether the learner appears to understand the concept rather than merely producing output that happens to work.

Do not reward unnecessary complexity. Distinguish required corrections from optional refinements and future-study topics.

## Teacher Report

Give extensive, concrete feedback with these elements:

1. **Assignment and verdict** - quote or accurately paraphrase the requested exercise and expected outcome, then rate it as `Complete`, `Mostly complete`, `Partially complete`, or `Not complete`.
2. **Evidence checked** - identify relevant files, code paths, commands, and observed results.
3. **What was done well** - explain specific successful decisions and why they work in Rust.
4. **Required corrections** - list correctness, compilation, or missing-requirement issues in priority order. Include clickable file and line references. Explain the underlying concept and the consequence; do not merely prescribe replacement code.
5. **Code-quality feedback** - discuss idioms, ownership choices, error handling, naming, structure, and complexity. Label nonessential advice as optional.
6. **Edge cases and tests** - describe covered and missing cases and suggest focused tests. Avoid giving away the entire solution when a hint can teach the concept.
7. **Concept check** - ask two to four short questions that test whether the learner understands the main Rust ideas used by the assignment.
8. **Next action** - give a small ordered correction plan and say whether the learner is ready to proceed to the next study day.

Lead with findings that affect the verdict. Keep compliments evidence-based. Explain compiler messages and Rust concepts in language accessible to a TypeScript backend developer, using TS comparisons only when they clarify the issue.

When code is incorrect, prefer progressive teaching:

- First identify the behavior or rule being violated.
- Then explain why Rust behaves that way.
- Then give a focused hint.
- Provide a full corrected implementation only if the user explicitly requests the solution.

Do not lower the verdict for unrelated pre-existing defects, but clearly identify any such defect that prevents validation or integration.
