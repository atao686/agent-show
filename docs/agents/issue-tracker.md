# Issue tracker: Local Markdown

Issues and specs for this repository live as Markdown files under `.scratch/`.

## Conventions

- One feature per directory: `.scratch/<feature-slug>/`
- The spec is `.scratch/<feature-slug>/spec.md`
- Implementation issues are one file per ticket at `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`
- Triage state is recorded as a `Status:` line near the top of each issue or spec
- `ready-for-agent` means the work is fully specified and ready for an autonomous implementation agent
- Comments and conversation history append under a `## Comments` heading

## Publishing

When an engineering skill says “publish to the issue tracker”, create or update the appropriate Markdown file under `.scratch/<feature-slug>/`.

## Switching trackers

If the repository later gains a GitHub or GitLab remote, replace this document with the corresponding tracker workflow before publishing further issues.
