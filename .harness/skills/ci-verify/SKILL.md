# CI Verify

Use this stage to record build, lint, typecheck, tests, and CI status.

## Required Record

In `ci_result/`, record:

- Command or CI job
- Exit status
- Test counts when applicable
- Failures and links or logs
- Final pass/fail conclusion

Do not mark CI as passed from status alone if expected tests are zero.
