# BrainCrust
A simple brainf\*k interpreter written in rust

# Installing 

## Building from source
- Clone the repo
```bash
git clone https://github.com/DiegoCaballeroRuiz/BrainCrust && cd BrainCrust/
```

- Run `cargo build --release` and use the executable located at `target/release/braincrust`.

## Local instalation from source
- Clone the repo
```bash
git clone https://github.com/DiegoCaballeroRuiz/BrainCrust && cd BrainCrust/
```
- Run `cargo install --path .`
- Add `~/.cargo/bin/` to the `$PATH` variable
- Use the newly aquired `braincrust` binary

# Usage
```bash
$ braincrust --help
Usage: braincrust <FILE>

Arguments:
  <FILE> Brainf*k file to run

Options:
  -h, --help Print help braincrust <FILE>
```
