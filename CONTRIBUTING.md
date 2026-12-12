# Contributing

## Reporting a bug

Open an issue with the bug report form. Include the console output, but remove your bot token first.

## Changing code

1. Fork the repo and create a branch.
2. Set up the bot as described in the [README](README.md#run-it).
3. Keep one job per file. The code has no comments, so pick names that explain it.
4. Run these before you push. All of them must pass without warnings:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

5. Open a pull request and say what changed and why.

Commit messages start with the area and use lowercase, for example `speech: skip empty messages`.

By taking part you agree to the [code of conduct](CODE_OF_CONDUCT.md).
