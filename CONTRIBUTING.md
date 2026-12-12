# contributing

prs are welcome. if you're planning something big, open an issue first so we can talk through it before you spend hours coding.

## dev setup

1. fork and clone the repo.
2. make sure you're on rust 1.88+.
3. keep each pr focused on one thing.
4. run these before pushing:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## pull requests

tell me what changed and why. if you tweaked a shader or how things render, drop a screenshot or quick note on what it looks like. keep commit messages plain and direct.

## ai generated code

low effort ai generated code is not welcome here. if you used ai to help, you still need to understand it, test it, and make sure it fits the rest of the repo. pasting in generated code without reading it or running the checks above will get the pr closed. be honest about it in the pr and take responsibility for what you send.

## code of conduct

by contributing, you agree to follow [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
