# Development

* Clone the repo: `git clone https://github.com/szabgab/google-contacts-csv.rs/`

### Run tests:

```
cargo test
```

## Release and publish

* Update version number in this file and in Cargo.toml to 0.2.0
* Update the CHANGES.md file

```
cargo fmt
cargo clippy
cargo test
git add .
git commit -m "prepare for 0.2.0"
git push
cargo publish
git tag -a v0.2.0 -m "publish version v0.2.0"
git push --tags
```


