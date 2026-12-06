# Lexicon

A simple Rust CLI that prints a random name and description from my `names.json` file.

The point of this project was just to experiment with Rust a little bit, so I picked something small and simple but also something I will actually use. I name most of my projects after mythologies or The Elder Scrolls series, so now I have a program I can run to pick me a name whenever I start a new project.

## Example

```
$ lexicon
Valenwood: Forested province of Tamriel, home of the Bosmer.
```

## Install

Requires Rust and Cargo.

```
git clone https://github.com/Peejidle/lexicon.git
cd lexicon
cargo install --path .
```

This installs the binary to `~/.cargo/bin`. Make sure that directory is on your `PATH`, then run `lexicon` from anywhere.

## Names

The names live in `names.json`, an array of objects that each have a `name` and a `description`:

```json
{ "name": "Akatosh", "description": "Dragon god of time and chief of the Nine Divines." }
```

The file is baked into the binary at compile time, so after adding or changing names, run `cargo install --path .` again to update the installed version.
