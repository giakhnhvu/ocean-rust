## Post-Task Verification

After completing any coding task, proactively verify the changes before reporting completion. Do not wait for the user to request verification.

1. **Compilation**
   - Run `cargo check --locked`.
   - Fix all compilation errors.

2. **Linting**
   - Run `cargo clippy --all-targets --all-features --locked -- -D warnings`.
   - Fix warnings and errors introduced by the changes.

3. **Testing**
   - Run relevant tests using `cargo test --locked`.
   - Fix failing tests caused by the changes.
   - Report the number of tests executed.
   - If no tests exist, explicitly report that zero tests were executed.
   - Do not claim meaningful test coverage when no tests exist.

4. **RustRover diagnostics**
   - Check available RustRover inspections and diagnostics for warnings and errors.
   - Pay attention to unresolved references, type errors, unused imports, unused variables, and other IDE inspections.
   - If RustRover diagnostics cannot be accessed directly, explicitly disclose this limitation. Never claim RustRover is clean based solely on successful Cargo commands.

5. **Automatic correction**
   - Fix discovered issues without waiting for user approval, provided they are within the scope of the task.
   - Repeat verification after making corrections.
   - Do not suppress warnings merely to achieve a clean result.

6. **Final report**
   - Summarize implemented changes.
   - Report verification results for each command.
   - Disclose remaining warnings, errors, failed checks, or inaccessible IDE diagnostics.

Do not run `cargo fmt` or `cargo fmt --check` as part of post-task verification. Formatting is handled separately by Git commit/push hooks.

Never report a task as fully completed while known compilation errors remain.
