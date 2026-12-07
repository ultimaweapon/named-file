# Named File
[![Crates.io Version](https://img.shields.io/crates/v/named-file)](https://crates.io/crates/named-file)

This small crate provides `NamedFile`, which encapsulates `std::fs::File` and its name. The `NamedFile` is comparable using its name and can be a key in any collections.

## Breaking changes in 0.2

- `NamedFile::new` now requires `T` to implement `AsRef<Path>`.
- `NamedFile` no longer implement `AsRef<Path>`. Use `NamedFile::name` to access the name instead.

## License

This project is licensed under either of

- Apache License, Version 2.0
- MIT License

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Named File by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
