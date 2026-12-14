pub struct CourseNote {
    pub notebook: &'static str,
    pub title: &'static str,
    pub tags: &'static str,
    pub body: &'static str,
    pub order: i64,
}

pub const COURSE_NOTES: &[CourseNote] = &[
    CourseNote {
        notebook: "rust-notebook",
        title: "00. Start here",
        tags: "course, rust, roadmap, start-here",
        order: 2_000_000,
        body: r##"# Welcome

This notebook assumes you have never programmed in Rust. It does **not** assume that words such as *variable*, *type*, *function*, or *compiler* are obvious.

The goal is not to memorize Rust. The goal is to build a mental model, type small programs, observe what happens, and then use those ideas to rebuild Folio.

## How to use every lesson

1. Read one note in order.
2. Type each example yourself. Do not copy it the first time.
3. Predict what will happen before running it.
4. Change one thing and run it again.
5. Do the small exercise without looking at the answer.
6. Continue only when the checkpoint feels comfortable.

Create a practice project outside Folio:

```sh
mkdir -p ~/Documents/rust-learning
cd ~/Documents/rust-learning
cargo new playground
cd playground
cargo run
```

### Every symbol above

- A line beginning with `$` is often shown as a terminal command. The `$` is a prompt marker; do not type it. These blocks omit `$`, so type the text exactly.
- `mkdir` means “make directory.”
- `-p` is an option that also creates missing parent directories and does not complain if the directory already exists.
- `~` means your home directory on macOS.
- `/` separates directories.
- `cd` means “change directory.”
- `cargo new playground` asks Cargo to create a Rust package named `playground`.
- `cargo run` compiles the package and runs the resulting program.

## The two notebooks

`rust-notebook` teaches the language in a safe order. `note-taking-app` then applies the same concepts to Folio. When the app notebook refers to ownership, enums, `Result`, closures, or traits, return to the matching Rust lesson if the idea is fuzzy.

## Rules that reduce confusion

- Read compiler errors from the top. The first error often causes the others.
- Keep examples tiny. A ten-line experiment teaches more than guessing inside a thousand-line app.
- Never hide a symbol from yourself. Ask: “What value is this? What type is it? Who owns it? Can it change?”
- A semicolon, ampersand, colon, quote, brace, and parenthesis each mean something. The lessons call them out.
- You are allowed to forget. Knowing where to look is a real skill.

## Checkpoint

You are ready for note 01 when you know that Cargo creates, compiles, and runs Rust packages—and that this notebook is meant to be followed in numeric order.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "01. Programs and compilers",
        tags: "course, rust, fundamentals, compiler",
        order: 1_999_000,
        body: r##"# What is a program?

A program is a precise list of instructions for a computer. You write those instructions as **source code**, which is text designed for humans and programming tools.

The processor in your Mac does not directly understand Rust source code. A program called a **compiler** translates Rust into machine code that the processor can execute.

```text
Rust source code → rustc compiler → machine-code executable → running process
```

- An **executable** is a file containing runnable machine code.
- A **process** is an executing instance of that file, with memory and operating-system resources.
- A **compile-time error** happens while translating the code.
- A **runtime error** happens after the program begins running.

## Why Rust exists

Rust aims to provide:

- predictable performance without a garbage collector;
- memory safety checked mostly at compile time;
- explicit error handling;
- high-level tools such as iterators, enums, pattern matching, and package management.

Rust’s most distinctive idea is **ownership**. Ownership lets the compiler determine when memory can be released and prevents many invalid memory accesses. We will build that idea slowly in notes 07 and 08.

## Source code is exact

```rust
fn main() {
    println!("Hello, Rust!");
}
```

This program contains several kinds of syntax:

- `fn` is a keyword. It introduces a function.
- `main` is an identifier: a name chosen for this function. For an executable, `main` is the entry point.
- `()` is an empty parameter list. This function receives no arguments.
- `{` and `}` are braces. They surround the function body.
- `println!` invokes a macro that prints a line. The `!` tells you this is a macro invocation rather than a normal function call.
- `(` and `)` pass input to the macro.
- `"Hello, Rust!"` is a string literal: text written directly in the source. The quote characters delimit the text and are not printed.
- `;` ends the statement.

Whitespace usually separates tokens and improves readability. Rust cares about tokens and structure, not indentation alone.

## Exercise

Change the string literal three times. Try removing one quote, one parenthesis, and the semicolon separately. Run `cargo check` after each change and read the first error. Restore the valid program afterward.

## Checkpoint

Explain, in your own words, the difference between source code, an executable, and a process. Point to the function body, macro call, string literal, and statement terminator in the example.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "02. Install Rust and meet Cargo",
        tags: "course, rust, installation, cargo, rustc",
        order: 1_998_000,
        body: r##"# The tools

Rust development normally uses three commands:

- `rustup` installs and updates Rust toolchains.
- `rustc` is the compiler.
- `cargo` creates packages, resolves dependencies, compiles code, runs programs, and runs tests.

Folio already has a project-local toolchain in `.tools/`. For general learning, install the normal toolchain from the official Rust site, then open a new terminal.

Verify the tools:

```sh
rustc --version
cargo --version
rustup show
```

`--version` is a long command-line option. Two leading hyphens conventionally introduce a full-word option. These commands print information; they do not modify a project.

## Create a package

```sh
cargo new hello-rust
cd hello-rust
cargo run
```

Cargo creates:

```text
hello-rust/
├── Cargo.toml
└── src/
    └── main.rs
```

- A **package** is a Cargo project described by one `Cargo.toml` manifest.
- A **crate** is a Rust compilation unit. This package initially contains one binary crate.
- `Cargo.toml` contains metadata and dependencies. TOML is a configuration language, not Rust.
- `src/main.rs` is the conventional entry file for a binary crate.

Useful commands:

```sh
cargo check
cargo run
cargo build
cargo test
cargo fmt
cargo clippy
```

- `check` type-checks the code without completing the final machine-code build, so it is usually fastest.
- `run` builds when necessary, then starts the executable.
- `build` produces an executable without starting it.
- `test` builds and runs tests.
- `fmt` applies standard formatting.
- `clippy` reports suspicious or needlessly complicated code.

## Debug and release builds

`cargo build` creates an easier-to-debug build in `target/debug/`. `cargo build --release` enables optimizations and writes to `target/release/`. The literal word `release` is the value of a command-line flag; it is not Rust syntax.

## Exercise

Create `hello-rust`, run every command above, and inspect the directory after building. Do not edit anything inside `target/`; Cargo owns generated build output.

## Checkpoint

You should know which file to edit, which command gives quick feedback, and why `Cargo.toml` is not Rust source code.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "03. First program, token by token",
        tags: "course, rust, syntax, functions, macros",
        order: 1_997_000,
        body: r##"# Read code as structure

Replace `src/main.rs` with:

```rust
fn main() {
    let name = "Hasan";
    println!("Hello, {name}!");
}
```

Run it with `cargo run`.

## Line 1

```rust
fn main() {
```

- `fn` declares a function.
- `main` is the required entry-point name for this binary.
- `()` says the function has zero parameters.
- `{` begins a block.

## Line 2

```rust
let name = "Hasan";
```

- `let` creates a variable binding.
- `name` is the binding’s identifier.
- `=` is the assignment operator here: evaluate the right side, then bind the result to the name on the left.
- `"Hasan"` is a string literal. Its type is `&str`, pronounced “reference to string slice.” For now, think of it as borrowed, fixed text stored in the program.
- `;` turns the operation into a complete statement.

The spaces are conventional. `let name="Hasan";` means the same thing but is harder to scan.

## Line 3

```rust
println!("Hello, {name}!");
```

- `println!` is a macro name.
- `{name}` inside the formatting string asks the macro to display the value bound to `name`.
- The braces inside the quoted string are formatting placeholders. They are characters in the string literal interpreted by the macro; they do not create a Rust block.
- The final `!` inside the greeting is ordinary text. The `!` after `println` is Rust macro-call syntax.

## Comments

```rust
// This comment continues to the end of the line.
let answer = 42; // Comments can follow code.
```

The two `/` characters start a line comment. Comments are for readers and are ignored by the compiler.

## Exercise

Create variables named `city` and `year`, then print: `I am learning Rust in CITY in YEAR.` Use one `println!` call and formatting placeholders.

Possible answer:

```rust
fn main() {
    let city = "Pune";
    let year = 2026;
    println!("I am learning Rust in {city} in {year}.");
}
```

`2026` is an integer literal. Unlike `"2026"`, it represents a number rather than text.

## Checkpoint

Be able to explain why `{name}` and the function’s outer `{ ... }` use the same brace characters for different purposes.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "04. Variables, types, and literals",
        tags: "course, rust, variables, types, literals",
        order: 1_996_000,
        body: r##"# Bindings are immutable by default

```rust
let pages = 10;
```

`pages` is bound to the integer value `10`. Rust infers the type from how the value is used. The binding is immutable: your code cannot assign another value to it.

```rust
let mut pages = 10;
pages = pages + 1;
```

- `mut` is a keyword meaning this binding may be mutated.
- The second `=` replaces the stored value.
- `pages + 1` reads the current value, applies numeric addition, and produces a new value.

Mutability is a property of the binding, not of the name as English text.

## Type annotations

```rust
let count: i32 = 12;
```

- `:` means “has type” in this declaration.
- `i32` is a signed 32-bit integer type. “Signed” means it can represent negative values.
- `12` is an integer literal.

Common scalar types:

```rust
let temperature: f64 = 24.5;
let is_saved: bool = true;
let initial: char = 'F';
let count: u64 = 1_000;
```

- `f64` is a 64-bit floating-point number. `24.5` has a decimal point.
- `bool` has exactly two values: `true` and `false`. They are keywords, without quotes.
- `char` stores one Unicode scalar value. Character literals use single quotes: `'F'`.
- `u64` is an unsigned 64-bit integer. It cannot represent negative values.
- `_` inside a numeric literal is a visual separator. `1_000` equals `1000`.

Text uses double quotes:

```rust
let label: &str = "Draft";
```

`&str` is borrowed string data. The `&` means “reference,” and `str` is Rust’s string-slice type. We will compare it with owned `String` in note 09.

## Tuples and arrays

```rust
let point: (i32, i32) = (10, 20);
let colors: [&str; 3] = ["green", "cream", "ink"];
```

- `(i32, i32)` is a tuple type with two possibly independent positions, both `i32` here.
- `(10, 20)` is a tuple literal.
- `[&str; 3]` means an array containing exactly three `&str` values. The semicolon in this **type** separates element type from length.
- `[...]` is an array literal. Commas separate elements.

Access positions with zero-based indexes:

```rust
println!("{} {}", point.0, colors[1]);
```

`point.0` accesses tuple field zero. `colors[1]` accesses the second array element. The two `{}` placeholders consume the two following arguments in order.

## Shadowing

```rust
let title = "  Draft  ";
let title = title.trim();
```

The second `let` creates a new binding that shadows the earlier one. Shadowing can change type; mutation cannot.

## Exercise

Model a note using separate bindings for title, word count, pinned state, and rating. Add explicit types. Print them.

## Checkpoint

Know the difference between `"F"`, `'F'`, `42`, `42.0`, `true`, `[1, 2]`, and `(1, 2)`.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "05. Functions and expressions",
        tags: "course, rust, functions, expressions",
        order: 1_995_000,
        body: r##"# Functions transform inputs into outputs

```rust
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}
```

## The signature

- `fn` starts a function declaration.
- `word_count` is the function name, written in Rust’s usual `snake_case` style.
- `text: &str` declares one parameter named `text` with type `&str`.
- `->` introduces the return type.
- `usize` is an unsigned integer type sized for the current machine. Collection lengths and indexes commonly use it.

## The body

`text.split_whitespace().count()` is one expression built with method calls.

- `.` accesses a method on the value to its left.
- `split_whitespace()` creates an iterator over whitespace-separated pieces.
- The empty parentheses mean the method receives no explicit arguments.
- The second `.count()` consumes the iterator and returns how many pieces it produced.
- There is **no semicolon** after the final expression, so its value becomes the function’s return value.

Compare:

```rust
fn broken() -> i32 {
    5;
}
```

`5` is an expression with value five. `5;` is an expression statement whose value is discarded. The block then has the unit value `()`, which does not match `i32`.

## Calling a function

```rust
let words = word_count("one two three");
```

- The argument is the string literal `"one two three"`.
- The returned `usize` is bound to `words`.
- Arguments are supplied by position.

## Explicit return

```rust
fn first_word(text: &str) -> &str {
    if text.is_empty() {
        return "";
    }
    text.split_whitespace().next().unwrap_or("")
}
```

`return` immediately leaves the function. `""` is an empty string literal. Idiomatic Rust usually lets the last expression return naturally, but an early return can simplify exceptional branches.

## An expression can contain a block

```rust
let label = if words == 1 { "word" } else { "words" };
```

The `if` expression produces one of two `&str` values. `==` compares for equality; it does not assign. Both branches must produce compatible types.

## Exercise

Write `reading_minutes(words: usize) -> usize`. Return at least one minute, and otherwise round upward assuming 200 words per minute. Hint: modern integers provide `.div_ceil(200)`.

## Checkpoint

Explain why removing or adding a semicolon can change a function’s result.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "06. Decisions, loops, and match",
        tags: "course, rust, control-flow, loops, match",
        order: 1_994_000,
        body: r##"# `if` chooses a branch

```rust
let words = 450;

if words == 0 {
    println!("Empty note");
} else if words < 200 {
    println!("Quick note");
} else {
    println!("Longer read");
}
```

- `==` compares equality.
- `<` means less than.
- Conditions must be `bool`; Rust does not treat `0` or an empty string as false.
- `else if` checks another condition only when earlier conditions were false.

## `for` loops over values

```rust
for number in 1..=3 {
    println!("Lesson {number}");
}
```

- `for` begins iteration.
- `number` is a new binding for the current item.
- `in` separates the binding from the iterable value.
- `1..=3` is an inclusive range containing 1, 2, and 3.
- `1..3` would exclude 3.

## `while` repeats while true

```rust
let mut attempts = 0;
while attempts < 3 {
    attempts += 1;
}
```

`+=` is compound assignment. `attempts += 1` is a concise form of `attempts = attempts + 1`.

## `loop` repeats until told to stop

```rust
let result = loop {
    break 42;
};
```

`loop` has no condition. `break 42` exits and makes the entire loop expression produce `42`. `continue` skips the rest of the current iteration.

## `match` handles shapes explicitly

```rust
let command = "save";

match command {
    "save" => println!("Saving"),
    "quit" => println!("Closing"),
    other => println!("Unknown command: {other}"),
}
```

- `match` evaluates `command` once.
- Each left side is a **pattern**.
- `=>` separates a pattern from the expression to run.
- Commas separate arms.
- String literals match those exact values.
- `other` matches any remaining value and binds it to that name.
- Rust requires exhaustive matching: every possible value must be handled.

## Exercise

Loop over `1..=10`. Print `"even"` for numbers divisible by two and `"odd"` otherwise. The remainder operator is `%`; `number % 2 == 0` tests for evenness.

## Checkpoint

Know when you would use `if`, `for`, `while`, `loop`, and `match`.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "07. Ownership",
        tags: "course, rust, ownership, memory",
        order: 1_993_000,
        body: r##"# Why ownership exists

Programs need memory. A local integer such as `i32` has a small fixed size, so copying it is cheap. A growable `String` owns a buffer whose size is known only at runtime. Rust needs a reliable rule for releasing that buffer exactly once.

The core rules are:

1. Every value has an owner.
2. There can be only one owner at a time.
3. When the owner goes out of scope, the value is dropped.

## Scope

```rust
fn main() {
    {
        let title = String::from("Draft");
        println!("{title}");
    } // title leaves scope; its buffer is released here
}
```

- `String::from("Draft")` calls the associated function `from` on the `String` type.
- `::` accesses an item associated with a type or module.
- `String` is an owned, growable UTF-8 string.
- The inner braces create a nested scope.

## Move

```rust
let first = String::from("Draft");
let second = first;
println!("{second}");
```

Assigning `first` to `second` **moves** ownership. Rust invalidates `first`, preventing two owners from trying to release the same buffer.

This does not compile after the move:

```rust
println!("{first}");
```

## Clone

```rust
let first = String::from("Draft");
let second = first.clone();
```

`.clone()` deliberately duplicates the owned data. Now each `String` owns a separate buffer. Cloning can allocate memory, so its explicit spelling makes the cost visible.

## Copy values

```rust
let first = 42;
let second = first;
println!("{first} {second}");
```

Integers implement the `Copy` trait. Assignment copies the small value, so both bindings remain valid. Types whose cleanup matters, such as `String`, do not implement `Copy`.

## Functions can take ownership

```rust
fn print_and_drop(text: String) {
    println!("{text}");
}

let note = String::from("Hello");
print_and_drop(note);
```

Passing `note` moves the `String` into parameter `text`. It is dropped when the function ends. The caller cannot use `note` afterward.

Returning a value transfers ownership back out:

```rust
fn make_title() -> String {
    String::from("New note")
}
```

## Exercise

Create one `String`, move it to a second binding, observe the compiler error when using the first, then fix it in two ways: use the second binding, and clone before moving.

## Checkpoint

For any `String`, be able to answer: who owns it now, when will it be dropped, and did this operation move, borrow, or clone it?
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "08. Borrowing and references",
        tags: "course, rust, borrowing, references, slices",
        order: 1_992_000,
        body: r##"# Borrow instead of transferring ownership

```rust
fn word_count(text: &String) -> usize {
    text.split_whitespace().count()
}

let note = String::from("one two three");
let count = word_count(&note);
println!("{note} has {count} words");
```

- `&String` is a shared reference to a `String`.
- `&note` creates a reference by borrowing `note`.
- The function may read through the reference but does not own the `String`.
- When the function returns, the borrow ends and the caller still owns `note`.

Prefer accepting `&str` for read-only text:

```rust
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}
```

Both `&String` and string literals can be viewed as `&str`, so this signature is more flexible.

## Shared and mutable references

```rust
fn add_heading(text: &mut String) {
    text.insert_str(0, "# ");
}

let mut note = String::from("Title");
add_heading(&mut note);
```

- `let mut note` allows the owned `String` binding to change.
- `&mut String` is a mutable reference type.
- `&mut note` creates an exclusive mutable borrow.
- `.insert_str(0, "# ")` inserts text at byte position zero.

Rust permits either:

- any number of shared `&T` references, or
- exactly one active mutable `&mut T` reference,

but not both at the same time. This prevents data races and accidental invalidation.

## Slices describe part of a value

```rust
let text = String::from("hello world");
let hello: &str = &text[0..5];
```

- `[0..5]` selects bytes from index zero up to, but excluding, five.
- The result borrows from `text`; it does not copy those bytes.
- UTF-8 characters can occupy multiple bytes, so arbitrary numeric slicing can panic. Prefer safe string methods unless you understand character boundaries.

Array slices work similarly:

```rust
let numbers = [10, 20, 30, 40];
let middle: &[i32] = &numbers[1..3];
```

`&[i32]` means a borrowed slice containing zero or more `i32` values.

## Dereferencing

```rust
let number = 5;
let reference = &number;
assert_eq!(*reference, 5);
```

`*reference` dereferences the reference to access the referred-to value. Method-call syntax often inserts needed borrowing and dereferencing automatically.

## Exercise

Write `fn shout(text: &mut String)` that appends `"!"` using `.push('!')`. Call it twice and print the result.

## Checkpoint

Explain why `fn inspect(text: &str)` can read caller-owned text without taking it away.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "09. String, &str, and UTF-8",
        tags: "course, rust, strings, utf8",
        order: 1_991_000,
        body: r##"# Two text types you will use constantly

```rust
let literal: &str = "hello";
let owned: String = String::from("hello");
```

`&str` is a borrowed view of valid UTF-8 text. A string literal is compiled into the program and usually borrowed for the entire run.

`String` owns a growable UTF-8 buffer. Use it when text must be built, edited, stored in a struct, or returned as newly owned data.

## Convert between them

```rust
let owned = "hello".to_string();
let view: &str = owned.as_str();
```

- `.to_string()` creates an owned `String`.
- `.as_str()` borrows a `String` as `&str`.
- Rust also performs a coercion from `&String` to `&str` in many function calls.

## Build text

```rust
let mut title = String::from("Rust");
title.push('!');
title.push_str(" notebook");
```

- `.push` accepts one `char`, written with single quotes.
- `.push_str` accepts `&str`, written here as a double-quoted string literal.

The `format!` macro returns a `String`:

```rust
let number = 7;
let title = format!("Lesson {number:02}");
```

`{number:02}` means format `number` with width two and leading zeroes, producing `"Lesson 07"`.

## Inspect text

```rust
let raw = "  Rust makes invalid states harder.  ";
let clean = raw.trim();
let lower = clean.to_lowercase();
let contains = lower.contains("rust");
```

- `.trim()` returns a borrowed slice without leading or trailing whitespace.
- `.to_lowercase()` creates a new `String` because characters may change.
- `.contains(...)` returns `bool`.

## Bytes are not characters

```rust
let text = "नमस्ते";
println!("bytes: {}", text.len());
println!("characters: {}", text.chars().count());
```

`.len()` on `str` returns bytes, not human-visible characters. `.chars()` iterates Unicode scalar values. Even scalar values do not perfectly equal displayed grapheme clusters, but they are safer than arbitrary byte indexing.

Rust does not support `text[0]` for strings because “the first item” is ambiguous and UTF-8 characters have variable byte widths.

## Lines and words

```rust
for line in text.lines() {
    println!("{line}");
}

let words = text.split_whitespace().count();
```

These methods return iterators, so they avoid allocating a new collection unless you request one.

## Exercise

Write `fn preview(text: &str) -> String` that trims input and returns at most the first 30 `char` values. Hint: `text.trim().chars().take(30).collect()`.

## Checkpoint

Know why Folio stores note fields as `String` but accepts temporary read-only text as `&str`.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "10. Structs and methods",
        tags: "course, rust, structs, methods",
        order: 1_990_000,
        body: r##"# Group related data

```rust
struct Note {
    title: String,
    body: String,
    pinned: bool,
}
```

- `struct` declares a new data type.
- `Note` uses `UpperCamelCase`, Rust’s convention for type names.
- Each field is `name: Type`.
- Commas separate fields. A trailing comma is allowed and helps future edits.

Create a value:

```rust
let note = Note {
    title: String::from("Ownership"),
    body: String::from("One owner at a time."),
    pinned: false,
};
```

The first `Note` names the type; the braces construct a value. `false` is a Boolean literal. Access a field with `note.title`.

## Implement behavior

```rust
impl Note {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            body: String::new(),
            pinned: false,
        }
    }

    fn word_count(&self) -> usize {
        self.body.split_whitespace().count()
    }

    fn pin(&mut self) {
        self.pinned = true;
    }
}
```

- `impl Note` opens an implementation block for the type.
- `Self` is an alias for the type being implemented: `Note` here.
- `new` has no `self` parameter, so it is an associated function. Call it as `Note::new("Title")`.
- `String::new()` constructs an empty owned string.
- `&self` borrows the current `Note` immutably.
- `&mut self` borrows it mutably.
- `self.body` accesses a field through the borrowed struct.

## Field shorthand

When a variable and field share a name:

```rust
fn with_body(title: String, body: String) -> Note {
    Note { title, body, pinned: false }
}
```

`title` is shorthand for `title: title`.

## Update syntax

```rust
let copy = Note {
    title: String::from("Copy"),
    ..note
};
```

`..note` fills unspecified fields from `note`. Owned fields may move, making parts of `note` unavailable afterward.

## Derives

```rust
#[derive(Clone, Debug)]
struct Note { /* fields */ }
```

`#[...]` is an attribute. `derive` asks macros to generate implementations. `Clone` enables explicit duplication; `Debug` enables developer-oriented `{:?}` formatting.

## Exercise

Define a `Notebook` with a `name: String` and `note_count: usize`. Add `new`, `rename`, and `is_empty` methods.

## Checkpoint

Know the difference between `Note::new(...)`, `note.word_count()`, and `note.pin()`.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "11. Enums, Option, and Result",
        tags: "course, rust, enums, option, result, errors",
        order: 1_989_000,
        body: r##"# Enums model alternatives

```rust
enum Filter {
    All,
    Pinned,
    Notebook(String),
    Trash,
}
```

A `Filter` value is exactly one variant at a time. `Notebook(String)` carries additional data.

```rust
let filter = Filter::Notebook(String::from("Rust"));
```

`Filter::Notebook` identifies the variant. Parentheses construct it with one owned `String` field.

Handle variants with `match`:

```rust
match filter {
    Filter::All => println!("Every note"),
    Filter::Pinned => println!("Pinned notes"),
    Filter::Notebook(name) => println!("Notebook: {name}"),
    Filter::Trash => println!("Deleted notes"),
}
```

The `Notebook(name)` pattern extracts its inner `String` into `name`.

## `Option<T>` models presence or absence

Rust avoids null references in ordinary safe code. The standard enum is conceptually:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

`T` is a generic type parameter: the contained type can vary.

```rust
let selected: Option<i64> = Some(42);

match selected {
    Some(id) => println!("Selected {id}"),
    None => println!("Nothing selected"),
}
```

Never call `.unwrap()` merely to silence the type system. `unwrap` panics on `None`. Prefer `match`, `if let`, `.unwrap_or(default)`, or propagate absence appropriately.

```rust
if let Some(id) = selected {
    println!("Selected {id}");
}
```

`if let` handles one pattern and ignores the rest.

## `Result<T, E>` models success or failure

Conceptually:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

```rust
fn load_title() -> Result<String, std::io::Error> {
    let text = std::fs::read_to_string("title.txt")?;
    Ok(text)
}
```

- `Ok(text)` represents success and carries a `String`.
- `Err(error)` would represent failure.
- `?` returns early with the error when the result is `Err`; otherwise it extracts the success value.
- `std::io::Error` is a type reached through modules using `::`.

## Exercise

Write `fn parse_age(text: &str) -> Result<u32, std::num::ParseIntError>` using `text.parse::<u32>()`. The `::<u32>` part supplies a generic type argument because the compiler needs to know which number type to parse.

## Checkpoint

Use an enum when a value has a finite set of meaningful states, `Option` when it may be absent, and `Result` when an operation may fail with useful information.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "12. Collections and iterators",
        tags: "course, rust, collections, iterators, closures",
        order: 1_988_000,
        body: r##"# Growable sequences with `Vec<T>`

```rust
let mut titles: Vec<String> = Vec::new();
titles.push(String::from("Ownership"));
titles.push(String::from("Borrowing"));
```

- `Vec<String>` is a vector containing owned strings.
- Angle brackets contain a generic type argument.
- `Vec::new()` constructs an empty vector; the annotation tells Rust its element type.
- `.push(...)` appends one element and requires mutable access.

The macro form is concise:

```rust
let numbers = vec![10, 20, 30];
```

`vec!` is a macro; square brackets contain comma-separated elements.

Safe access returns `Option`:

```rust
if let Some(first) = titles.get(0) {
    println!("{first}");
}
```

`titles[0]` is shorter but panics if the vector is empty.

## Key-value storage

```rust
use std::collections::HashMap;

let mut counts = HashMap::new();
counts.insert("Rust", 3);
```

- `use` brings a path into the local naming scope.
- `HashMap` stores key-value pairs.
- Here inference determines the type as `HashMap<&str, i32>`.
- `.insert(key, value)` adds or replaces an entry.

## Iterators describe a pipeline

```rust
let long_titles: Vec<&String> = titles
    .iter()
    .filter(|title| title.len() > 5)
    .collect();
```

- `.iter()` borrows each element.
- `.filter(...)` retains items satisfying a predicate.
- `|title| title.len() > 5` is a closure.
- The `|...|` bars surround closure parameters.
- The closure body is an expression returning `bool`.
- `.collect()` consumes the iterator and builds a collection. The declared `Vec<&String>` tells it what to build.

Iterator ownership choices:

- `.iter()` produces shared references.
- `.iter_mut()` produces mutable references.
- `.into_iter()` consumes the collection and produces owned elements.

Transform with `map`:

```rust
let lengths: Vec<usize> = titles.iter().map(|title| title.len()).collect();
```

## Closures can capture surrounding values

```rust
let minimum = 5;
let is_long = |text: &str| text.len() >= minimum;
```

`>=` means greater than or equal to. The closure borrows `minimum` from its environment as needed.

## Exercise

Create a vector of five note titles. Use `iter`, `filter`, and `collect` to select titles containing `"Rust"`. Then use `map` to produce their lengths.

## Checkpoint

Read an iterator chain left to right: source, borrowing mode, transformations, final consumer.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "13. Traits, modules, and crates",
        tags: "course, rust, traits, generics, modules, cargo",
        order: 1_987_000,
        body: r##"# Traits describe shared behavior

```rust
trait Summary {
    fn summary(&self) -> String;
}

impl Summary for Note {
    fn summary(&self) -> String {
        format!("{} words", self.body.split_whitespace().count())
    }
}
```

- `trait Summary` declares a behavior contract.
- The semicolon after the trait method signature says implementations must provide the body.
- `impl Summary for Note` implements that trait for `Note`.

Use a trait bound:

```rust
fn print_summary(item: &impl Summary) {
    println!("{}", item.summary());
}
```

`impl Summary` in parameter position means “some concrete type implementing `Summary`.”

Generic spelling:

```rust
fn print_summary<T: Summary>(item: &T) { /* ... */ }
```

- `<T: Summary>` declares generic type `T` with a trait bound.
- `&T` borrows a value of that type.

## Modules organize names

```rust
mod store;
use store::Note;
```

`mod store;` declares a module whose source is normally `store.rs` or `store/mod.rs`. `use store::Note;` brings `Note` into the current scope. `pub` makes an item visible outside its module.

```rust
pub struct Note {
    pub title: String,
    body: String,
}
```

The type and `title` field are public; `body` remains private to its module.

## Crates and packages

A crate is one compilation unit. A package described by `Cargo.toml` can contain a library crate, binary crates, or both. `crate::` starts a path at the current crate root. `self::` and `super::` refer to the current and parent modules.

## Dependencies

```toml
[dependencies]
anyhow = "1"
rusqlite = { version = "0.37", features = ["bundled"] }
```

This is TOML:

- `[dependencies]` is a table header.
- `anyhow = "1"` requests a compatible 1.x release.
- The braces create an inline TOML table, not a Rust block.
- `features = ["bundled"]` enables dependency feature `bundled`.
- `Cargo.lock` records exact resolved versions for repeatable application builds.

After adding a crate, Rust paths often begin with its crate name:

```rust
use anyhow::Result;
```

## Exercise

Split a small program into `main.rs` and `note.rs`. Put `pub struct Note` in `note.rs`, declare `mod note;`, and import it with `use note::Note;`.

## Checkpoint

Know that a trait is behavior, a generic is type-parameterized code, a module organizes names, a crate is compiled, and a package is managed by Cargo.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "14. Errors, tests, and what’s next",
        tags: "course, rust, errors, tests, debugging, practice",
        order: 1_986_000,
        body: r##"# Treat errors as information

Compile frequently with:

```sh
cargo check
```

Start with the first error. A diagnostic usually includes:

- an error code such as `E0382`;
- the file, line, and column;
- a description;
- labels showing where values moved or types differed;
- sometimes a suggested fix.

Run `rustc --explain E0382` for a longer explanation of a code.

## Recoverable errors

Return `Result` and add context:

```rust
use anyhow::{Context, Result};

fn load(path: &str) -> Result<String> {
    std::fs::read_to_string(path)
        .with_context(|| format!("Could not read {path}"))
}
```

- `Result<String>` is `anyhow`’s convenient result alias with a flexible error type.
- `.with_context(...)` adds a human-readable explanation.
- `||` begins a closure with zero parameters.
- The closure runs only if an error needs context.

Use `panic!` or `.expect(...)` only for broken invariants or situations the program truly cannot handle. Do not use panic as routine input validation.

## Tests

```rust
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words() {
        assert_eq!(word_count("one two"), 2);
    }
}
```

- `#[cfg(test)]` includes the module only in test builds.
- `mod tests` creates a module.
- `use super::*` imports all visible names from the parent module. `*` is a glob.
- `#[test]` marks a test function.
- `assert_eq!(left, right)` fails unless values compare equal.

Run `cargo test`. A good test checks externally meaningful behavior and important edge cases: empty text, Unicode, persistence, invalid input.

## Debugging habits

- Reduce the failing case.
- Print temporary values with `dbg!(&value)`. The `&` avoids moving owned data.
- Confirm assumptions about type, ownership, and state transitions.
- Read code in data-flow order: where did this value come from, who changed it, where is it stored?
- Format and lint with `cargo fmt` and `cargo clippy`.

## Graduation exercise before Folio

Build a terminal notes program with:

- a `Note` struct;
- a `Vec<Note>`;
- functions to add, list, and search notes;
- an enum for commands;
- `Result` for file reading/writing;
- tests for search.

Use a plain text file first. The purpose is to combine ownership, borrowing, strings, collections, enums, and errors without a graphical interface.

## Final checkpoint

Move to `note-taking-app` when you can read a struct and `impl`, follow a `Result` with `?`, understand why a function accepts `&str` or `&mut self`, and use compiler errors as guidance rather than as a verdict.
"##,
    },
    CourseNote {
        notebook: "rust-notebook",
        title: "15. Syntax and literals reference",
        tags: "course, rust, syntax, literals, reference",
        order: 1_985_000,
        body: r##"# Keep this note as a reference

You do not need to memorize this list. Return whenever punctuation feels mysterious.

## Names and keywords

An **identifier** names something: `note`, `word_count`, `Note`, `T`. Rust convention uses `snake_case` for variables/functions/modules and `UpperCamelCase` for types/traits/enum variants.

Keywords have language-defined meaning: `let`, `mut`, `fn`, `struct`, `enum`, `impl`, `trait`, `match`, `if`, `else`, `for`, `while`, `loop`, `return`, `break`, `continue`, `use`, `mod`, `pub`, `self`, `Self`, `super`, `crate`, `where`, `async`, `await`, and others.

Raw identifiers can name something that collides with a keyword: `r#type`. The `r#` prefix says to treat `type` as an identifier.

## Literal values

```rust
let decimal = 42;
let separated = 1_000_000;
let hex = 0xff;
let octal = 0o77;
let binary = 0b1010;
let byte = b'A';
let float = 3.14;
let scientific = 2.5e3;
let truth = true;
let character = '🦀';
let text = "hello\nworld";
let raw = r#"quotes need no \" escaping here"#;
let bytes = b"ASCII bytes";
```

- Unsuffixed integers are inferred. Suffixes such as `42_u64` force a type.
- `0x`, `0o`, and `0b` select hexadecimal, octal, and binary.
- `b'A'` is one `u8` byte literal; it must be ASCII.
- `3.14` is floating-point; `e3` means multiply by ten to the third power.
- `'🦀'` is one `char`; `"..."` is string text.
- `\n` inside an ordinary string is a newline escape. `\\` represents one backslash and `\"` one quote.
- Raw strings begin with `r`, optional `#` markers, and a quote. Their contents are not escape-processed. The closing quote must have the same number of `#` markers.
- `b"..."` is a borrowed byte-string literal, not `&str`.

## Delimiters

- `( ... )` groups expressions, calls functions/macros, declares parameters, and constructs tuples.
- `{ ... }` creates blocks and bodies; after a type name it can construct a struct.
- `[ ... ]` creates arrays, indexes values, and appears in attributes as `#[...]`.
- `< ... >` commonly contains generic parameters or arguments: `Vec<String>`.

Meaning depends on context. Read the construct around the punctuation.

## Separators and paths

- `;` ends a statement or separates the repeated value from length in `[0; 5]`.
- `,` separates arguments, fields, items, tuple positions, and match arms.
- `:` separates a name from a type (`count: usize`) or a field from its value.
- `::` follows module/type paths: `std::fs`, `String::new`.
- `.` accesses fields and methods: `note.title`, `text.trim()`.
- `..` creates an exclusive range or fills remaining struct fields.
- `..=` creates an inclusive range.

## Assignment, comparison, and arithmetic

- `=` assigns or initializes; it does not compare.
- `==` and `!=` mean equal and not equal.
- `<`, `<=`, `>`, `>=` compare ordering.
- `+`, `-`, `*`, `/`, `%` mean addition, subtraction, multiplication, division, and remainder for supported types.
- `+=`, `-=`, `*=`, `/=`, `%=` calculate and assign.
- Integer division truncates: `5 / 2` is `2`. `5.0 / 2.0` is `2.5`.

## Boolean and bit operators

- `!value` negates a Boolean; `!` after a name invokes a macro, as in `println!`.
- `&&` and `||` are short-circuit Boolean AND and OR.
- `&`, `|`, `^`, `<<`, `>>` can be bitwise operators on integers.
- `&value` also creates a shared reference; `&mut value` creates a mutable reference. Context distinguishes borrowing from bitwise AND.
- `*reference` dereferences; between numeric expressions `*` multiplies.

## Functions, closures, and types

- `->` introduces a function return type.
- `=>` separates a match pattern from its result expression.
- `|x, y| expression` creates a closure.
- `_` ignores a pattern position or asks type inference to fill a type. Inside numeric literals it is only visual separation.
- `as` performs an explicit cast, such as `id as u64`.
- `?` propagates `Err` or `None` from a compatible function.
- `!` is also the never type in type position, meaning a computation never returns normally.

## Patterns

Patterns appear in `let`, parameters, `if let`, `while let`, and `match`:

```rust
let (x, y) = (10, 20);
match value {
    Some(number) if number > 0 => println!("positive {number}"),
    Some(_) => println!("not positive"),
    None => println!("missing"),
}
```

- `(x, y)` destructures a tuple.
- `Some(number)` destructures an enum variant.
- `_` matches anything without binding it.
- `if number > 0` after the pattern is a match guard.

## Attributes, macros, and documentation

- `#[derive(Debug)]` is an outer attribute applied to the next item.
- `#![allow(...)]` is an inner attribute applied to its containing item, often the crate.
- `macro_name!(...)` invokes a macro. Macro delimiters can be parentheses, brackets, or braces.
- `//` starts a line comment.
- `/* ... */` is a block comment and can nest in Rust.
- `///` documents the following item; `//!` documents the containing item.

## Lifetimes: recognize them before mastering them

```rust
fn first<'a>(text: &'a str) -> &'a str {
    text.split_whitespace().next().unwrap_or("")
}
```

`'a` is a lifetime parameter, not a character literal. It relates the returned reference’s validity to the input reference. Many simple functions use lifetime elision, allowing the compiler to infer this relationship without writing `'a`.

## Reading checklist

For an unfamiliar line, identify delimiters first, then keywords, names, literals, operators, and method/function calls. Finally ask what type and ownership each subexpression has. Complex Rust becomes manageable when read as nested small expressions.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "00. Rebuild Folio: roadmap",
        tags: "course, folio, app, roadmap, start-here",
        order: 1_000_000,
        body: r##"# The project you will build

You will rebuild this native macOS note-taking app using:

- Rust for all application code;
- GPUI Kit for the window, controls, layout, and rendering;
- SQLite through `rusqlite` for durable local data;
- FTS5, an SQLite full-text-search feature;
- Markdown source plus a formatted reading view;
- a macOS `.app` bundle for distribution.

No HTML, CSS, JavaScript, server, or account is involved.

## Do not start by retyping the finished app

Build vertical slices. At the end of each slice, the app should compile and demonstrate one complete behavior:

1. Open a window containing “Hello, Folio.”
2. Render a static three-column layout.
3. Model notes in memory and select one.
4. Edit a title and body.
5. Save and reload notes from SQLite.
6. Add notebooks, pins, Trash, and search.
7. Add Markdown reading mode and export.
8. Add shortcuts, accessibility, tests, and packaging.

Commit or copy a working checkpoint after every slice. When a later step breaks, compare it with the last working state.

## Read the existing app as a map

```text
src/main.rs   application state, actions, persistence wiring, startup
src/ui.rs     GPUI elements and visual layout
src/store.rs  SQLite schema and database operations
src/course.rs these learning notes
assets/       embedded first-run content and icon
scripts/      run, test, and bundle helpers
```

This separation is a design choice, not a Rust requirement.

## Your learning loop

For each app note:

1. Create the smallest version from the lesson.
2. Run `cargo check`.
3. Explain every new type and symbol aloud.
4. Run the app and exercise the behavior.
5. Compare with Folio’s source only after your version works.
6. Write one test where the behavior is mostly data rather than pixels.

## Definition of “understood”

You understand a line when you can answer:

- What value does it create or transform?
- What is the value’s type?
- Who owns it?
- Is anything borrowed, and for how long?
- What can fail?
- What state change should appear on screen or disk?

## Checkpoint

Create an empty directory for your own build, separate from this completed source. Name it something like `my-folio`. The next note begins there.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "01. Package and Cargo.toml",
        tags: "course, folio, cargo, setup",
        order: 999_000,
        body: r##"# Create your package

```sh
cargo new my-folio
cd my-folio
```

Open `Cargo.toml`:

```toml
[package]
name = "my-folio"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui-kit = "=0.7.1"
rusqlite = { version = "0.37", features = ["bundled"] }
chrono = "0.4"
anyhow = "1"
rust-embed = { version = "8", features = ["debug-embed"] }
```

This file uses TOML syntax:

- `[package]` begins a table named `package`.
- `name = "my-folio"` associates key `name` with a string value.
- `0.1.0` is inside quotes, so TOML treats it as text, not a decimal number.
- `edition = "2024"` selects Rust language edition 2024.
- `[dependencies]` lists external crates.
- `gpui-kit = "=0.7.1"` pins exactly version 0.7.1. The `=` is part of the version requirement string.
- `{ ... }` is a TOML inline table here.
- `features = ["bundled"]` is a TOML array containing one string.
- The `bundled` feature compiles SQLite with the application instead of depending on a system SQLite library.
- `debug-embed` ensures GPUI icons are embedded even in development bundles.

## Why each dependency exists

- `gpui-kit` re-exports GPUI and a styled component library.
- `rusqlite` provides Rust APIs for SQLite.
- `chrono` formats timestamps.
- `anyhow` simplifies application-level error propagation and context.
- `rust-embed` activates embedding behavior used by GPUI Kit assets.

Cargo resolves transitive dependencies and writes exact versions to `Cargo.lock`. Keep that lock file for an application.

## Confirm the empty project

```sh
cargo check
cargo run
```

The generated `src/main.rs` prints text in the terminal. At this point GPUI is downloaded but unused.

## Add a useful profile later

```toml
[profile.release]
strip = true
lto = "thin"
```

- `strip = true` removes many symbols unnecessary for running the release.
- `lto` means link-time optimization; `"thin"` requests a balanced mode.

Do not optimize early. Development speed matters while learning.

## Exercise

Remove one dependency at a time and run `cargo check`. Because the code does not use them yet, the project still checks. This demonstrates that declaring a dependency makes it available but does not automatically execute it.

## Checkpoint

Be able to distinguish Rust syntax in `.rs` files from TOML syntax in `Cargo.toml`.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "02. First GPUI window",
        tags: "course, folio, gpui, window, render",
        order: 998_000,
        body: r##"# Minimal window

Replace `src/main.rs` with:

```rust
use gpui_kit::*;

struct Hello;

impl Render for Hello {
    fn render(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().child("Hello, Folio")
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_window, cx| {
                cx.new(|_cx| Hello)
            })
            .expect("window should open");
        });
}
```

## Imports and the view type

- `use gpui_kit::*;` imports public names from the crate root. `*` is a glob. It is convenient for GPUI’s fluent API, though narrower imports are clearer in many libraries.
- `struct Hello;` declares a unit-like struct with no fields. The semicolon completes its declaration.
- `impl Render for Hello` implements GPUI’s `Render` trait for your type.

## The render method

- `&mut self` gives mutable borrowed access to this `Hello` value.
- `_window` is a mutable reference to the native window. Its leading underscore says it is intentionally unused.
- `_cx: &mut Context<Self>` is GPUI’s mutable context for this entity.
- `-> impl IntoElement` means the function returns some concrete type that can be converted into a GPUI element. The caller does not need its long exact type.
- `div()` creates a generic container element.
- `.child(...)` adds content using builder-style method chaining.

## Application startup

- `gpui_kit::application()` constructs the platform application.
- `.with_assets(...)` provides embedded icons and assets.
- `.run(|cx| { ... })` starts the event loop. `|cx|` is a closure with one parameter.
- `gpui_kit::init(cx)` registers component behavior and themes.
- `WindowOptions::default()` uses the `Default` trait to obtain ordinary options.
- `cx.new(|_cx| Hello)` creates a GPUI-managed entity containing your view state.
- `.expect(...)` extracts success or panics with the given message on failure. At top-level startup, inability to open the only window is treated as fatal in this learning version.

Run:

```sh
cargo run
```

## Exercise

Change the child text. Add `.bg(rgb(0xfffefa))`, `.text_size(px(24.))`, `.size_full()`, `.flex()`, `.items_center()`, and `.justify_center()` one at a time. Observe each effect.

`0xfffefa` is a hexadecimal integer literal. `0x` selects base 16; each pair `ff`, `fe`, `fa` represents red, green, and blue components. `24.` is a floating-point literal passed to `px`.

## Checkpoint

Understand that `Hello` owns view state, `render` describes the current element tree, and GPUI redraws when state is changed and notified.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "03. Three-pane layout",
        tags: "course, folio, gpui, layout, flexbox",
        order: 997_000,
        body: r##"# Think in nested boxes

Folio has a title strip above three horizontal panes:

```text
root (vertical)
├── title strip
└── workspace (horizontal)
    ├── sidebar: 218 px
    ├── note list: 304 px
    └── editor: remaining width
```

Start with static content:

```rust
fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().h(px(30.)).child("FOLIO / A PLACE TO THINK"))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .child(div().w(px(218.)).child("Sidebar"))
                .child(div().w(px(304.)).child("Notes"))
                .child(div().flex_1().min_w_0().child("Editor")),
        )
}
```

## Read the chain

Every method consumes or updates the builder and returns it for the next call.

- `.size_full()` requests full available width and height.
- `.flex()` uses flexible box layout.
- `.flex_col()` changes the main axis from horizontal to vertical.
- `.h(px(30.))` sets an exact height of 30 pixels.
- `.child(...)` inserts one child.
- `.flex_1()` lets an item grow to take remaining space.
- `.min_h_0()` allows a flex child to shrink below its content height, which is essential for nested scrolling.
- `.w(px(...))` sets width.
- `.min_w_0()` allows the editor to shrink rather than overflow horizontally.

## Add separators and color

```rust
div()
    .bg(rgb(0xf0f1eb))
    .border_r_1()
    .border_color(rgb(0xe8eae3))
```

- `.bg(...)` sets background color.
- `.border_r_1()` adds a one-pixel right border.
- `.border_color(...)` colors borders.

## Scrolling belongs to a bounded child

```rust
div()
    .id("notes-scroll")
    .flex_1()
    .min_h_0()
    .overflow_y_scroll()
```

- `.id(...)` gives the element stable identity across renders.
- `.overflow_y_scroll()` makes vertical overflow scroll.
- Without a bounded height supplied by the flex parent, the container may grow instead of scrolling.

## Exercise

Build the wireframe using loud temporary colors. Resize the window and confirm only the editor changes width. Then replace temporary colors with the final palette.

## Checkpoint

When something clips, ask which ancestor sets width, height, minimum size, and overflow. Layout bugs are usually relationships between boxes.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "04. State and rendering",
        tags: "course, folio, state, structs, enums, selection",
        order: 996_000,
        body: r##"# State is the source of truth

Define the data model:

```rust
#[derive(Clone, Debug)]
struct Note {
    id: i64,
    title: String,
    body: String,
    notebook: String,
    pinned: bool,
    trashed: bool,
}

#[derive(Clone, PartialEq)]
enum Filter {
    All,
    Pinned,
    Notebook(String),
    Trash,
}

struct Folio {
    notes: Vec<Note>,
    selected: Option<i64>,
    filter: Filter,
}
```

- `i64` is a signed 64-bit integer used for SQLite row IDs.
- `Vec<Note>` owns a growable sequence of notes.
- `Option<i64>` is `Some(id)` when a note is selected and `None` otherwise.
- Deriving `PartialEq` lets you compare filters with `==`.

Initialize with sample notes inside `Folio::new`:

```rust
fn new() -> Self {
    let notes = vec![Note {
        id: 1,
        title: "First note".to_string(),
        body: "Hello".to_string(),
        notebook: "Personal".to_string(),
        pinned: false,
        trashed: false,
    }];

    Self {
        selected: notes.first().map(|note| note.id),
        notes,
        filter: Filter::All,
    }
}
```

`notes.first()` returns `Option<&Note>`. `.map(|note| note.id)` transforms `Some(&Note)` into `Some(i64)` while preserving `None` for an empty vector. `Note.id` is `Copy`, so reading it does not move from the borrowed note.

## Derive visible state

```rust
fn visible_notes(&self) -> Vec<&Note> {
    self.notes
        .iter()
        .filter(|note| match &self.filter {
            Filter::All => !note.trashed,
            Filter::Pinned => note.pinned && !note.trashed,
            Filter::Notebook(name) => &note.notebook == name && !note.trashed,
            Filter::Trash => note.trashed,
        })
        .collect()
}
```

- `&self` only borrows state.
- Returned `&Note` references borrow from `self`.
- `&&` means logical AND and short-circuits.
- `!note.trashed` negates a Boolean.
- `match &self.filter` borrows the filter instead of moving its `String`.

## Events mutate state

GPUI click handlers commonly use `cx.listener`:

```rust
.on_click(cx.listener(|this, _, _, cx| {
    this.filter = Filter::Pinned;
    cx.notify();
}))
```

- `this` is mutable Folio state supplied by GPUI.
- `_` parameters are event and window values ignored here.
- `cx.notify()` schedules another render so the screen reflects new state.

## Exercise

Render sample note cards from `visible_notes`. Clicking one should set `selected = Some(id)`. Highlight the selected card by comparing IDs.

## Checkpoint

The interface should contain no separate, hidden truth. It is a projection of `Folio` state.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "05. Editing and autosave",
        tags: "course, folio, gpui, inputs, events, autosave",
        order: 995_000,
        body: r##"# Inputs have their own GPUI-managed state

Add fields to `Folio`:

```rust
title: Entity<InputState>,
body: Entity<TextareaState>,
```

`Entity<T>` is a handle to state managed by GPUI. You clone the handle cheaply; GPUI owns the underlying state and controls access through contexts.

Create them while you have a window and context:

```rust
let title = cx.new(|cx| {
    InputState::new(window, cx)
        .placeholder("Untitled note")
});

let body = cx.new(|cx| {
    TextareaState::new(window, cx)
        .auto_grow(18, 10_000)
        .placeholder("Let a thought find its way onto the page…")
});
```

- `cx.new` creates an entity.
- The inner closure receives that entity’s construction context.
- `.auto_grow(18, 10_000)` gives minimum and maximum row counts. `10_000` is ten thousand; underscores improve readability.
- The ellipsis `…` is a Unicode character inside the string literal.

Render controls:

```rust
Input::new(&self.title)
Textarea::new(&self.body)
```

These component values borrow the entity handles for this render.

## Subscribe to edits

Store subscriptions in the view so they remain alive:

```rust
_subscriptions: Vec<Subscription>,
```

Create one:

```rust
let subscription = cx.subscribe_in(
    &title,
    window,
    |this, _input, event, _window, cx| {
        if matches!(event, InputEvent::Change) {
            this.copy_inputs_into_selected_note(cx);
        }
    },
);
```

- `subscribe_in` observes events from the entity in this window.
- `matches!(value, pattern)` returns whether a value fits a pattern.
- `InputEvent::Change` is the relevant enum variant.
- A leading underscore in `_subscriptions` suppresses the unused-field warning; the field’s real purpose is lifetime retention.

Read a value:

```rust
let title = self.title.read(cx).value().to_string();
```

- `.read(cx)` obtains shared access to input state.
- `.value()` returns borrowed/shared text.
- `.to_string()` makes an owned copy suitable for the `Note` struct.

## Selection must update controls

When selecting another note, call `set_value` on both input entities. This programmatic update should not be treated as a user edit; GPUI’s `set_value` suppresses change emission while replacing content.

## Important title-height lesson

A large font needs a matching line box. Folio explicitly styles its title with a 58-pixel outer height and 44-pixel line height. Calling `.h(...)` on this component alone originally affected only multiline input, which clipped Georgia’s ascenders. Inspect the resulting component semantics when a style method seems ignored.

## Exercise

Edit two in-memory notes, switch between them, and prove each retains its own content before adding SQLite.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "06. SQLite persistence",
        tags: "course, folio, sqlite, rusqlite, persistence",
        order: 994_000,
        body: r##"# Put database work behind one type

Create `src/store.rs`:

```rust
use anyhow::{Context, Result};
use rusqlite::{Connection, params};
use std::path::Path;

pub struct Store {
    conn: Connection,
}
```

- `Connection` owns an open SQLite connection.
- The field is private so other modules cannot issue arbitrary queries.
- `Path` is a platform-aware borrowed filesystem path type.
- `params!` is a macro that builds parameter collections for SQL statements.

## Open and initialize

```rust
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .context("Could not open the notes database")?;

        conn.execute_batch(
            "PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS notebooks (
                 name TEXT PRIMARY KEY
             );
             CREATE TABLE IF NOT EXISTS notes (
                 id INTEGER PRIMARY KEY,
                 title TEXT NOT NULL,
                 body TEXT NOT NULL,
                 notebook TEXT NOT NULL REFERENCES notebooks(name),
                 pinned INTEGER NOT NULL DEFAULT 0,
                 trashed INTEGER NOT NULL DEFAULT 0,
                 updated INTEGER NOT NULL
             );"
        )?;

        Ok(Self { conn })
    }
}
```

The quoted content is SQL, interpreted by SQLite:

- `PRAGMA foreign_keys=ON` enables referential-integrity checks for this connection.
- `CREATE TABLE IF NOT EXISTS` is safe to run repeatedly.
- `TEXT NOT NULL` requires a text value.
- `PRIMARY KEY` uniquely identifies rows.
- `REFERENCES notebooks(name)` requires the notebook to exist.
- SQLite represents Booleans as integers `0` and `1` here.
- `Ok(Self { conn })` returns a successful `Store`; field shorthand moves `conn` into it.

## Parameterized writes

```rust
conn.execute(
    "INSERT INTO notes(title, body, notebook, pinned, trashed, updated)
     VALUES(?, ?, ?, ?, ?, ?)",
    params![title, body, notebook, false, false, updated],
)?;
```

The `?` characters inside SQL are parameter placeholders. They are unrelated to Rust’s `?` operator after the call. Parameters keep data separate from SQL syntax, handle quotes correctly, and prevent SQL injection.

## Query rows

```rust
let notes = conn
    .prepare("SELECT id, title, body FROM notes ORDER BY updated DESC")?
    .query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            body: row.get(2)?,
        })
    })?
    .collect::<rusqlite::Result<Vec<_>>>()?;
```

- `[]` is an empty parameter array.
- Column indexes are zero-based and must match the `SELECT` order.
- `_` in `Vec<_>` asks inference to determine element type.
- The inner results are collected before the outer `?` propagates any row error.

## Data location

Use `~/Library/Application Support/Folio/notes.sqlite` on macOS. Create its parent directory before opening. Do not store mutable data inside the `.app` bundle.

## Exercise

Implement `open`, `notes`, `create`, and `save`. Start the app, create a note, quit, restart, and confirm it survives.

## Checkpoint

You should be able to point out Rust syntax, SQL syntax, and the boundary where typed row data becomes a Rust `Note`.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "07. Ordering and selection",
        tags: "course, folio, state, sorting, selection",
        order: 993_000,
        body: r##"# Derived lists need deterministic order

Folio places pinned notes first, then sorts by most recent edit:

```rust
notes.sort_by(|a, b| {
    b.pinned
        .cmp(&a.pinned)
        .then(b.updated.cmp(&a.updated))
        .then(b.id.cmp(&a.id))
});
```

- `.sort_by(...)` mutates the vector.
- The closure receives borrowed elements `a` and `b`.
- `.cmp(...)` returns `Ordering::Less`, `Equal`, or `Greater`.
- The usual ascending comparison would be `a.cmp(b)`. Reversing operands to `b.cmp(a)` gives descending order.
- `.then(...)` evaluates the next ordering when the previous comparison is equal.
- The final ID comparison makes ties deterministic.

## Keep selection valid

After filtering, searching, or moving a note to Trash, the selected ID may no longer be visible.

```rust
let ids = self.visible_ids();

if !ids.contains(&self.selected.unwrap_or(-1)) {
    self.select(ids.first().copied(), window, cx);
}
```

- `.unwrap_or(-1)` uses sentinel `-1` when selection is `None`; database IDs are positive here.
- `.first()` returns `Option<&i64>`.
- `.copied()` converts it to `Option<i64>` because `i64` implements `Copy`.

An alternative avoids the sentinel:

```rust
let selected_is_visible = self
    .selected
    .is_some_and(|id| ids.contains(&id));
```

## Avoid borrowing conflicts

This often fails:

```rust
let note = self.current();
self.selected = None;
println!("{}", note.title);
```

`note` borrows from `self`, so mutating overlapping state while that borrow remains active may be rejected. End the borrow earlier or clone the small snapshot you need:

```rust
let note = self.current().cloned();
self.selected = None;
```

The explicit clone trades some allocation for simple event-handler code. Measure before optimizing.

## Stable element identity

```rust
div().id(("note", note.id as u64))
```

- The tuple combines a static label and numeric ID.
- `as u64` casts the positive database ID to an unsigned value required by this ID form.
- Stable IDs help GPUI preserve interaction state across renders.

## Exercise

Create five notes with identical timestamps, pin two, and confirm ordering remains stable. Trash the selected note and ensure another visible note becomes selected.

## Checkpoint

Every state transition should preserve invariants: selected notes exist, selected notes are visible, and displayed controls match selection.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "08. Notebooks, pins, and Trash",
        tags: "course, folio, notebooks, pinning, trash",
        order: 992_000,
        body: r##"# Small features are state transitions

Pinning changes one Boolean:

```rust
fn toggle_pin(&mut self) {
    if let Some(note) = self.current_mut() {
        note.pinned = !note.pinned;
    }
}
```

`!` negates the current Boolean. A robust version saves the database row and restores the old in-memory value if saving fails.

## Make mutation transactional in memory

```rust
fn mutate_note(
    &mut self,
    change: impl FnOnce(&mut Note),
) -> Result<()> {
    let note = self.current_mut().context("No note selected")?;
    let before = note.clone();
    change(note);

    if let Err(error) = self.store.save(note) {
        *note = before;
        return Err(error);
    }
    Ok(())
}
```

- `impl FnOnce(&mut Note)` accepts a closure callable once with mutable note access.
- The closure encapsulates the particular change.
- `let before = note.clone()` creates rollback state.
- `if let Err(error) = ...` matches only failure.
- `*note = before` dereferences the mutable reference and replaces its value.

Call it:

```rust
self.mutate_note(|note| note.pinned = !note.pinned)?;
```

## Trash is a reversible state

Do not immediately delete a row. Set `trashed = true`. The ordinary filters exclude trashed notes; `Filter::Trash` includes them. Restore by setting it back to `false`.

This is safer and makes the user’s action recoverable. Permanent deletion would need a separate, explicit confirmation flow.

## Notebooks

Store notebook names in their own table and refer to them from notes. Use `INSERT OR IGNORE` only when silently keeping an existing name is intended. For a user-facing “create notebook” action, report a duplicate clearly.

Validate before SQL:

```rust
let name = name.trim();
anyhow::ensure!(!name.is_empty(), "Give your notebook a name.");
anyhow::ensure!(name.chars().count() <= 40, "Name is too long.");
```

- `ensure!(condition, message)` returns an error when the condition is false.
- `.chars().count()` handles Unicode scalar values rather than bytes.

## Exercise

Implement pin, move-to-notebook, Trash, and restore. For each action, write down the state before, desired state after, possible database failure, and rollback behavior.

## Checkpoint

UI buttons are the surface. The real feature is a well-defined, recoverable state transition.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "09. Full-text search",
        tags: "course, folio, sqlite, fts5, search",
        order: 991_000,
        body: r##"# Why use an index?

Scanning every note body works for tiny data, but a full-text index is designed for language-like search. Create an FTS5 virtual table linked to `notes`:

```sql
CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
    title,
    body,
    tags,
    content='notes',
    content_rowid='id',
    tokenize='unicode61'
);
```

This is SQL:

- A virtual table is implemented by an SQLite extension rather than ordinary row storage.
- `content='notes'` says the real content lives in `notes`.
- `content_rowid='id'` links FTS row IDs to note IDs.
- `unicode61` tokenizes Unicode-aware text.

## Keep the index synchronized

Create `AFTER INSERT`, `AFTER UPDATE`, and `AFTER DELETE` triggers. A trigger is SQL that runs automatically after a table event. Folio’s `store.rs` contains the exact three-trigger setup.

## Treat user text as text

FTS query syntax gives punctuation special meaning. Turn every whitespace-separated user token into a quoted prefix term:

```rust
let expression = query
    .split_whitespace()
    .map(|token| {
        format!("\"{}\"*", token.replace('"', "\"\""))
    })
    .collect::<Vec<_>>()
    .join(" AND ");
```

Read the escaped literals carefully:

- The Rust string begins and ends with `"` delimiters in source.
- `\"` inside a Rust string produces one literal double-quote character.
- FTS double quotes make the token literal rather than an operator.
- Doubling quotes inside the token escapes them for FTS.
- `*` after the quoted term enables prefix matching.
- `AND` requires every entered word.

The resulting value is still supplied as a SQL parameter:

```rust
"SELECT rowid FROM notes_fts
 WHERE notes_fts MATCH ?
 ORDER BY rank"
```

## Combine global search with UI filters

Choose a clear rule. Folio’s active search spans all non-trashed notebooks. When Trash is open, searching can stay within Trash. Make the heading say “Search results” so the scope is visible.

## Tests that matter

Test:

- words in title, body, and tags;
- prefix search;
- Unicode text;
- quotes and punctuation;
- edits removing old indexed text;
- trashed-note visibility at the UI filtering layer.

## Exercise

Search for `rust*`, a quote character, an emoji, and a phrase containing `AND`. The application should return results or no results—not a SQL/FTS syntax error.

## Checkpoint

User input is data. Escape it for the query language and bind it separately from SQL.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "10. Markdown and export",
        tags: "course, folio, markdown, export, async",
        order: 990_000,
        body: r##"# Two views of one body string

The note body remains Markdown source in a `String`. Write mode renders `Textarea`; read mode renders parsed Markdown.

```rust
if self.read_mode {
    div().child(
        TextView::markdown(("markdown", note.id as u64), note.body.clone())
            .selectable(true)
            .scrollable(false)
    )
} else {
    div().child(Textarea::new(&self.body))
}
```

In actual fluent rendering, `.when(...)` often avoids returning incompatible element types from ordinary `if` branches.

- `TextView::markdown` parses Markdown and creates a rich text element.
- The tuple provides stable identity unique to the note.
- `.selectable(true)` allows text selection and copying.
- `.scrollable(false)` lets the outer document scroller control scrolling.
- `note.body.clone()` gives the element owned source text for this render.

## Toggle state and focus

```rust
fn toggle_read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.read_mode = !self.read_mode;
    if !self.read_mode {
        self.body.update(cx, |state, cx| state.focus(window, cx));
    } else {
        self.focus.focus(window, cx);
    }
    cx.notify();
}
```

When the editable control disappears, move focus to a stable root handle. Otherwise keyboard actions may remain associated with an element no longer rendered.

## Native export is asynchronous

```rust
let receiver = cx.prompt_for_new_path(
    &documents_dir,
    Some("note.md"),
);
```

The operating system owns the save panel. It returns later through a receiver. Await it in a GPUI task, then perform filesystem writing on a background executor so the UI thread remains responsive.

The nested result shape matters:

- the receiver can be canceled or disconnected;
- the platform operation can fail;
- the user can choose `None` by canceling;
- writing the selected file can fail.

Handle all four paths. Show a useful error without discarding the note still held in memory.

## Filename safety

Replace path separators such as `/` and `:` in suggested filenames. The chosen save path should come from the native panel rather than concatenating untrusted title text into a directory path.

## Exercise

Write Markdown containing headings, bold text, a list, a block quote, and a code fence. Confirm reading mode, selection, source recovery, and exported text all agree.

## Checkpoint

The stored value is Markdown source; write and read modes are two presentations of the same data.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "11. Shortcuts and accessibility",
        tags: "course, folio, keyboard, accessibility, errors",
        order: 989_000,
        body: r##"# Actions separate intent from input

Declare GPUI actions:

```rust
actions!(folio, [NewNote, FindNote, ToggleRead, ToggleFocus, ExportNote]);
```

The macro generates action types. Bind keys:

```rust
cx.bind_keys([
    KeyBinding::new("cmd-n", NewNote, None),
    KeyBinding::new("cmd-k", FindNote, None),
    KeyBinding::new("cmd-e", ToggleRead, None),
]);
```

- The outer `[...]` is an array literal.
- Each `KeyBinding::new` creates one value.
- `None` means the binding is not restricted to a particular key context.

Handle the same action from the root:

```rust
.on_action(cx.listener(
    |this, _: &NewNote, window, cx| this.new_note(window, cx)
))
```

Menus and buttons can dispatch the same action, preventing duplicated behavior.

## Focus is state

Keep a stable `FocusHandle` on the root. After hiding the sidebar, switching read/write mode, opening or closing a dialog, or removing the selected note, decide deliberately where keyboard focus goes.

Do not assume clicking a custom `div` makes it a button for assistive technology.

```rust
div()
    .role(Role::Button)
    .aria_label("New note")
    .on_click(...)
```

Prefer the styled `Button` component when practical. Icon-only buttons need an accessibility label even when they have a visual tooltip.

Inputs need meaningful labels:

```rust
Input::new(&self.title).aria_label("Note title")
```

## Errors must preserve agency

For a save failure:

- keep the user’s edited text in memory;
- show that changes are not safely stored;
- give enough context to act;
- avoid claiming “saved” until persistence succeeds.

Do not log sensitive note content. Database error context should describe the operation, path when useful, and cause.

## Exercise

Use only the keyboard to create a note, edit it, search, switch modes, enter focus mode, exit focus mode, and export. Then inspect the accessibility tree with macOS Accessibility Inspector or VoiceOver.

## Checkpoint

A feature is incomplete when it only works with a mouse and perfect storage conditions.
"##,
    },
    CourseNote {
        notebook: "note-taking-app",
        title: "12. Tests and packaging",
        tags: "course, folio, testing, packaging, macos",
        order: 988_000,
        body: r##"# Test behavior where it is cheapest and strongest

Storage and search are mostly data, so unit tests are valuable:

```rust
#[test]
fn saves_and_reloads_a_note() {
    let store = test_store();
    let mut note = store.create("Personal").unwrap();
    note.title = "Persistent".to_string();
    store.save(&note).unwrap();

    let loaded = store.notes().unwrap();
    assert!(loaded.iter().any(|item| item.title == "Persistent"));
}
```

Every `unwrap` here means the test should fail immediately if setup or the operation fails. That is appropriate in test code because the test runner reports the failure.

Avoid tests that merely repeat implementation details. Test persistence across reopening, Unicode search, punctuation safety, updates removing old FTS terms, and Trash state.

Run the quality gate:

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

- `--all-targets` checks binaries, tests, examples, and other targets.
- `--locked` refuses to change `Cargo.lock`.
- The standalone `--` passes later options to Clippy rather than Cargo.
- `-D warnings` promotes warnings to errors.

## A macOS app bundle

```text
Folio.app/
└── Contents/
    ├── Info.plist
    ├── MacOS/Folio
    └── Resources/Folio.icns
```

- `MacOS/Folio` is the compiled release executable.
- `Info.plist` declares bundle name, identifier, executable, icon, and minimum OS version.
- `Folio.icns` is the icon set.

Local development signing:

```sh
codesign --force --deep --sign - dist/Folio.app
codesign --verify --deep --strict dist/Folio.app
```

The `-` signing identity means ad-hoc signing. It is suitable for your own Mac but is not public Developer ID signing or Apple notarization.

## Final manual checklist

- First launch creates a usable library.
- New note, edit, autosave, quit, and restart preserve data.
- Search updates after edits and handles punctuation.
- Move, pin, Trash, and restore maintain valid selection.
- Write/read and focus modes preserve keyboard behavior.
- Markdown export writes the expected file.
- The title does not clip at different window sizes.
- The release `.app` runs without Cargo source directories.

## Version two ideas

Choose one at a time: Markdown import, note attachments, a dark theme, saved window state, notebook rename, or cloud sync. Write its data model and failure cases before touching the UI.

## Graduation checkpoint

Rebuild from an empty package without copying entire files. Looking up an API is normal. The achievement is understanding the data flow and being able to explain why each piece exists.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "00. Start here",
        tags: "course, rust, advanced, roadmap",
        order: 3_000_000,
        body: r##"# Advanced Rust, without mystery

This notebook begins where `rust-notebook` ends. You should first be comfortable with ownership, borrowing, structs, enums, `Result`, traits, closures, and iterators. You do **not** need to be an expert.

The subjects here are called “advanced” because they combine several basic ideas, not because they require special talent:

1. Advanced lifetimes describe relationships between borrowed values.
2. Smart pointers package ownership with extra behavior.
3. Threads run work concurrently on operating-system threads.
4. Async Rust lets many waiting operations share a smaller number of threads.
5. Macros generate Rust syntax.
6. Unsafe Rust permits a few operations the compiler cannot prove safe.

Read the lessons in order. Type every small example in a separate practice crate. A useful command is:

```sh
cargo new advanced_playground
cd advanced_playground
cargo run
```

`cargo new` creates a package. `cd` changes the terminal’s current directory. `cargo run` compiles the binary and runs it.

## The safety ladder

Prefer the simplest tool that solves the problem:

```text
ordinary ownership and borrowing
        ↓
standard-library abstractions
        ↓
threads or async when concurrency is needed
        ↓
macros when repeated syntax is the real problem
        ↓
unsafe only behind a small, tested safe API
```

“Advanced” does not mean “better.” A normal function is clearer than a macro when both work. A borrowed reference is simpler than `Rc`. Safe Rust is preferable to unsafe Rust whenever it can express the design.

## How to study a difficult example

For every line, ask four questions:

- Who owns each value?
- How long must each borrow remain valid?
- Which thread or task may access the value?
- What invariant makes the operation safe?

An **invariant** is a condition that must always remain true. For example, a `String` must contain valid UTF-8, and an ordinary reference must point to a valid, properly aligned value for its whole lifetime.

## Checkpoint

Continue when you can explain why an advanced feature should be introduced to solve a specific problem, rather than merely because it exists.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "01. Advanced lifetimes",
        tags: "course, rust, lifetimes, borrowing, variance",
        order: 2_999_000,
        body: r##"# Lifetimes describe borrowed relationships

A lifetime is not a timer and usually does not change how long a value lives. A lifetime annotation tells the compiler how references in a function or type are related.

Start with a function that returns one of two borrowed strings:

```rust
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() { left } else { right }
}
```

Read the signature token by token:

- `fn` begins a function definition.
- `longest` is the function name.
- `<'a>` declares a lifetime parameter named `'a`.
- The apostrophe starts a lifetime name; `'a` is not a character literal because it has no closing apostrophe.
- `left: &'a str` means `left` is a shared reference to string data valid for at least `'a`.
- `right: &'a str` applies the same relationship to `right`.
- `-> &'a str` says the returned reference cannot outlive the lifetime common to the inputs.
- The final expression uses `if` as an expression. There is no semicolon, so its selected reference is returned.

The compiler chooses `'a` as the portion where both input borrows are valid. In practice, that is limited by the shorter-lived input.

This is rejected:

```rust,compile_fail
let outer = String::from("outside");
let answer;
{
    let inner = String::from("in");
    answer = longest(outer.as_str(), inner.as_str());
}
println!("{answer}");
```

`inner` is dropped at the closing `}`. Because `answer` might refer to `inner`, using it afterward would be unsafe. The lifetime annotation lets the compiler detect that possibility.

## Lifetime elision

Rust permits omitted annotations in common signatures:

```rust
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
```

This works through **lifetime elision rules**. The important rules are:

1. Each input reference receives its own inferred lifetime.
2. If exactly one input lifetime exists, it is assigned to every elided output reference.
3. In a method, the lifetime of `&self` or `&mut self` is assigned to elided output references.

Elision removes repetitive spelling; it does not remove the relationship.

## References inside structs

```rust
#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_line(&self) -> &str {
        self.text.lines().next().unwrap_or("")
    }
}
```

- `struct Excerpt<'a>` declares that an `Excerpt` contains a borrow.
- `text: &'a str` ties that field to external string data.
- `impl<'a>` declares `'a` for the implementation block.
- `Excerpt<'a>` selects the struct with that lifetime argument.
- `&self` borrows the `Excerpt`; method elision connects the returned `&str` to that borrow.

An `Excerpt` cannot outlive the string it references. If a struct should own independent text, use `String` instead.

## Multiple lifetimes

```rust
fn announce_and_return<'text, 'msg>(
    text: &'text str,
    message: &'msg str,
) -> &'text str {
    println!("{message}");
    text
}
```

The return value is tied only to `'text`, not to `'msg`. Separate names communicate that `message` may disappear without invalidating the returned reference.

## Lifetime bounds

```rust
struct Ref<'a, T: ?Sized> {
    value: &'a T,
}
```

`T: ?Sized` means `T` may or may not have a compile-time-known size. The `?` relaxes the usual implicit `Sized` bound. This permits values such as `str`. Because `value` is `&'a T`, the compiler also understands that `T` must remain valid for `'a`.

You may see an explicit outlives bound:

```rust
fn choose<'a, 'b: 'a>(short: &'a str, long: &'b str) -> &'a str {
    if short.is_empty() { long } else { short }
}
```

`'b: 'a` reads “`'b` outlives `'a`.” Therefore a `&'b str` may be shortened to `&'a str`.

## `'static` is often misunderstood

`'static` means a reference may remain valid for the rest of the program:

```rust
let name: &'static str = "Folio";
```

String literals are embedded in the program binary, so their data is available for the program’s entire run. This does **not** mean the variable `name` itself can never be dropped. It means its referenced data remains valid.

A bound such as `T: 'static` usually means `T` contains no borrowed data with a shorter lifetime. An owned `String` satisfies it even though that `String` will eventually be dropped.

## Higher-ranked trait bounds

Occasionally a callback must work for a borrow of *any* lifetime:

```rust
fn apply_to_text<F>(f: F)
where
    F: for<'a> Fn(&'a str),
{
    let local = String::from("temporary");
    f(local.as_str());
}
```

`for<'a>` means “for every possible lifetime `'a`.” `Fn(&'a str)` means the callable can accept a reference using that lifetime. This is called a higher-ranked trait bound, often abbreviated HRTB.

## Exercise

Create a `Title<'a>` struct containing `text: &'a str`. Add a method returning the first nonempty line. Then try to return a `Title` that borrows a `String` created inside the function. Read the compiler error and explain which owner would be dropped too early.

## Checkpoint

You are ready when you can say: lifetime annotations connect borrows; they do not manually extend a value’s life.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "02. Smart pointers",
        tags: "course, rust, box, rc, arc, refcell, mutex, pointers",
        order: 2_998_000,
        body: r##"# Ownership with extra behavior

A pointer is a value that identifies another location in memory. References such as `&T` are pointers that borrow. A **smart pointer** owns or manages data and implements traits such as `Deref` and `Drop` to provide additional behavior.

## `Box<T>`: one owner, heap allocation

```rust
let number = Box::new(42_i32);
println!("{}", *number);
```

- `Box<T>` owns one value of type `T` stored on the heap.
- `Box::new(...)` is an associated function; `::` selects it from `Box`.
- `42_i32` is the integer literal `42` with suffix `i32`.
- `*number` dereferences the box to access its contained `i32`.
- When `number` leaves scope, the box and its contained value are dropped.

Boxes enable recursive types because a box has a known pointer-sized representation:

```rust
enum List {
    Node(i32, Box<List>),
    End,
}
```

Without `Box`, `Node` would contain another full `List`, which might contain another forever, so its size could not be calculated. `Box<List>` has a fixed size.

## `Deref` and deref coercion

```rust
fn print_length(text: &str) {
    println!("{}", text.len());
}

let owned = Box::new(String::from("notes"));
print_length(&owned);
```

Rust can convert `&Box<String>` to `&String`, then to `&str`, by repeatedly using `Deref`. This automatic conversion is **deref coercion**. Prefer ordinary borrowing; write explicit `*` only when it clarifies or is required.

## `Drop`: cleanup at scope end

```rust
struct Trace(&'static str);

impl Drop for Trace {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}
```

- `struct Trace(&'static str);` is a tuple struct with field index `0`.
- `impl Drop for Trace` implements the standard `Drop` trait.
- `drop` receives `&mut self` so cleanup can mutate the value before its storage is reclaimed.
- You must not directly call `value.drop()`. To drop early, call `std::mem::drop(value)`, which takes ownership.

## `Rc<T>`: multiple owners on one thread

```rust
use std::rc::Rc;

let title = Rc::new(String::from("Shared title"));
let second = Rc::clone(&title);
println!("owners = {}", Rc::strong_count(&title));
```

`Rc` means reference counted. `Rc::clone(&title)` increments a counter rather than deeply copying the string. The allocation is dropped when the strong count reaches zero.

Use `Rc<T>` only for single-threaded shared ownership. `Rc<T>` is deliberately not `Send` and not `Sync`.

## `RefCell<T>`: checked borrowing at runtime

```rust
use std::cell::RefCell;

let count = RefCell::new(0_u32);
*count.borrow_mut() += 1;
println!("{}", count.borrow());
```

`RefCell` permits mutation through a shared `RefCell` value. The ordinary borrowing rules still exist, but they are checked while the program runs:

- Any number of immutable `borrow()` guards may coexist.
- Exactly one `borrow_mut()` guard may exist.
- Violating those rules causes a panic.

The guard’s scope matters:

```rust
{
    let mut value = count.borrow_mut();
    *value += 1;
} // the mutable guard is dropped here

let read = count.borrow();
```

## `Rc<RefCell<T>>`: shared mutable state, single-threaded

```rust
let shared = Rc::new(RefCell::new(Vec::<String>::new()));
let view = Rc::clone(&shared);
view.borrow_mut().push(String::from("first"));
```

Read the layers from outside inward: `Rc` provides multiple owners; `RefCell` provides runtime-checked mutation; `Vec<String>` is the actual value. This combination is useful in some UI object graphs, but it can hide data flow. Do not use it automatically.

## `Arc<T>` and `Mutex<T>`: sharing across threads

```rust
use std::sync::{Arc, Mutex};

let shared = Arc::new(Mutex::new(0_u32));
let copy = Arc::clone(&shared);
```

`Arc` means atomically reference counted. Atomic counter operations make ownership safe across threads, with some cost. `Mutex` means mutual exclusion: only one thread may access the protected value at a time. The threads lesson develops this combination.

## `Weak<T>` breaks ownership cycles

Two `Rc` values that strongly own each other never reach a count of zero. Use a non-owning `Weak<T>` link for back-references:

```rust
use std::rc::{Rc, Weak};

let owner = Rc::new(String::from("notebook"));
let observer: Weak<String> = Rc::downgrade(&owner);

if let Some(value) = observer.upgrade() {
    println!("{value}");
}
```

`upgrade()` returns `Option<Rc<T>>` because the owner may already have been dropped.

## Selection guide

- Use `Box<T>` for one owner, heap allocation, trait objects, or recursive types.
- Use `Rc<T>` for multiple owners on one thread.
- Add `RefCell<T>` when that single-threaded shared value requires interior mutation.
- Use `Arc<T>` for multiple owners across threads.
- Add `Mutex<T>` or `RwLock<T>` when cross-thread shared state must mutate.
- Use `Weak<T>` for observers or back-links that must not keep data alive.

## Exercise

Build a `Node` with a `String` name and a `RefCell<Vec<Rc<Node>>>` containing children. Add a `Weak<Node>` parent field. Explain why the child link is strong and the parent link is weak.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "03. Threads and channels",
        tags: "course, rust, threads, channels, send, sync, mutex",
        order: 2_997_000,
        body: r##"# Concurrent work on operating-system threads

Concurrency means multiple pieces of work make progress during overlapping time. Parallelism means work literally executes at the same instant, usually on different CPU cores. Threads may provide both.

## Spawn and join

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        for number in 1..=3 {
            println!("worker: {number}");
        }
    });

    println!("main thread");
    handle.join().expect("worker thread panicked");
}
```

- `thread::spawn` starts a new OS thread and returns a `JoinHandle`.
- `|| { ... }` is a closure with no parameters; the space between the bars is empty.
- `1..=3` is an inclusive range containing `1`, `2`, and `3`.
- `join()` waits for the worker to finish.
- `join()` returns a `Result` because the worker could panic.
- `expect(...)` unwraps success or panics with the supplied message.

Output order is not guaranteed. The operating system schedules the threads.

## Move captured values into a thread

```rust
let names = vec![String::from("A"), String::from("B")];

let handle = thread::spawn(move || {
    println!("{names:?}");
});

handle.join().unwrap();
```

The `move` keyword transfers captured values into the closure. A spawned thread might outlive the function that created it, so it cannot normally borrow a local variable. Ownership makes `names` valid for the worker’s lifetime. The original thread can no longer use `names` after the move.

## Message passing with channels

```rust
use std::sync::mpsc;

let (sender, receiver) = mpsc::channel::<String>();

thread::spawn(move || {
    sender.send(String::from("saved")).unwrap();
});

let message = receiver.recv().unwrap();
println!("{message}");
```

- `mpsc` means multiple producer, single consumer.
- `(sender, receiver)` is tuple destructuring.
- `::<String>` is the turbofish syntax supplying the channel’s message type.
- `send` takes ownership of the message.
- `recv` blocks until a message arrives or every sender is dropped.

Clone a sender to create multiple producers:

```rust
let another_sender = sender.clone();
```

Iteration receives messages until all senders close:

```rust
for message in receiver {
    println!("received {message}");
}
```

## Shared state with `Arc<Mutex<T>>`

```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0_u32));
let mut handles = Vec::new();

for _ in 0..4 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut guard = counter.lock().unwrap();
        *guard += 1;
    }));
}

for handle in handles {
    handle.join().unwrap();
}

println!("{}", *counter.lock().unwrap());
```

- `_` is a discard pattern because the loop number is unused.
- Each iteration clones the `Arc`, not the `Mutex` or integer.
- `lock()` waits for exclusive access and returns a `LockResult<MutexGuard<T>>`.
- A mutex is **poisoned** if a thread panics while holding it; that is why locking returns a result.
- The guard implements `DerefMut`, so `*guard += 1` modifies the integer.
- The lock is released automatically when `guard` is dropped.

Keep lock scopes short. Never perform slow I/O while holding a lock unless the design specifically requires it.

## `Send` and `Sync`

These marker traits express thread-safety properties:

- `T: Send` means ownership of a `T` may move to another thread.
- `T: Sync` means `&T` may be shared between threads safely.

Most ordinary owned types are both. `Rc<T>` is neither because its counter is not atomic. `Arc<T>` can be `Send` and `Sync` when its contained type allows it. These traits are `unsafe` to implement manually because an incorrect implementation can permit data races.

## Scoped threads

`thread::scope` lets a worker borrow local data because Rust guarantees every scoped thread joins before the scope ends:

```rust
let numbers = vec![2, 4, 6];

thread::scope(|scope| {
    scope.spawn(|| println!("{numbers:?}"));
});
```

The worker borrows `numbers`; no `move` is required. It cannot escape the scope.

## Common failures

- A deadlock occurs when threads wait forever for locks held by one another.
- A data race is unsynchronized concurrent access where at least one access writes. Safe Rust prevents data races.
- A race condition is broader: timing changes behavior even if memory access is technically safe.
- Creating thousands of OS threads can exhaust resources; use a thread pool for many CPU jobs.

## Exercise

Spawn four threads. Give each thread a cloned sender and a different number. Have it send the number’s square. Drop the original sender, iterate over the receiver, and sum the four results. Explain why dropping the original sender is necessary for the loop to finish.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "04. Async and await",
        tags: "course, rust, async, await, future, runtime, tokio",
        order: 2_996_000,
        body: r##"# Concurrency for work that spends time waiting

Async Rust is especially useful for network, file, timer, and UI-adjacent work where operations often wait. It does not automatically make CPU-heavy calculations faster.

## An async function returns a future

```rust
async fn greeting() -> String {
    String::from("hello")
}
```

- `async fn` defines an asynchronous function.
- Calling `greeting()` does not immediately run the body to completion.
- It returns an anonymous type implementing `Future<Output = String>`.
- `Output = String` is an associated type equality: completing the future produces a `String`.

A future is a value representing work that may finish later. It makes progress only when polled by an **executor**.

## `.await` pauses the current task

```rust
async fn decorated_greeting() -> String {
    let text = greeting().await;
    format!("*** {text} ***")
}
```

`.await` waits for the future’s result without blocking the entire executor thread. If the future is not ready, the task yields control so another task may run. Later the executor polls it again.

`.await` is only legal inside an `async` context, such as an `async fn` or `async { ... }` block.

## A runtime supplies the executor and I/O reactor

The standard library defines `Future` but intentionally does not ship a general async runtime. A common learning runtime is Tokio. In a practice crate:

```sh
cargo add tokio --features full
```

Then:

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    sleep(Duration::from_millis(100)).await;
    println!("finished");
}
```

- `#[tokio::main]` is an attribute macro that generates a synchronous entry point and starts a Tokio runtime.
- `Duration::from_millis(100)` represents one hundred milliseconds.
- Tokio’s `sleep` returns a future.
- `.await` yields instead of putting the whole executor thread to sleep.

Dependency APIs change over time, so consult the installed crate’s documentation when writing a real project.

## Sequential versus concurrent waiting

Sequential:

```rust
let first = fetch_one().await;
let second = fetch_two().await;
```

The second operation begins after the first finishes. Concurrent:

```rust
let (first, second) = tokio::join!(fetch_one(), fetch_two());
```

`join!` is a macro that polls both futures concurrently on the current task. It returns a tuple of outputs when both complete.

Spawning creates an independently scheduled task:

```rust
let handle = tokio::spawn(async move {
    greeting().await
});

let text = handle.await.expect("task panicked");
```

- `async move { ... }` creates a future and moves captured values into it.
- `tokio::spawn` usually requires the future to be `Send + 'static` because the runtime may move it between worker threads.
- Awaiting the `JoinHandle` returns a result because the task may panic or be cancelled.

`'static` here does not mean the task runs forever. It means the spawned future cannot borrow short-lived local data.

## Timeouts and cancellation

```rust
use tokio::time::{timeout, Duration};

let result = timeout(Duration::from_secs(2), greeting()).await;

match result {
    Ok(text) => println!("{text}"),
    Err(_) => println!("timed out"),
}
```

`timeout` wraps another future. Its output distinguishes completion from elapsed time. Dropping many futures cancels their remaining work, but cancellation safety depends on the operation: verify whether partially completed state can be retried safely.

## Async traits and boxed futures

Modern Rust permits `async fn` in traits in many use cases:

```rust
trait Loader {
    async fn load(&self, id: u64) -> String;
}
```

Dynamic dispatch (`dyn Loader`) has additional constraints because the generated future type is anonymous. Libraries may instead return a pinned boxed future:

```rust
use std::{future::Future, pin::Pin};

trait DynLoader {
    fn load<'a>(
        &'a self,
        id: u64,
    ) -> Pin<Box<dyn Future<Output = String> + Send + 'a>>;
}
```

Read inside outward:

- `dyn Future<Output = String> + Send + 'a` is a trait object producing `String`, safe to send, and valid for `'a`.
- `Box<...>` owns that dynamically dispatched future on the heap.
- `Pin<...>` prevents moves that could invalidate self-references inside the future’s state machine.

You rarely need to write this type as a beginner, but recognizing it makes async library signatures less intimidating.

## Never block an async executor casually

Do not call long blocking operations inside an async task. They prevent other tasks on that executor thread from running. Tokio provides `spawn_blocking` for blocking or CPU-heavy work:

```rust
let value = tokio::task::spawn_blocking(|| expensive_calculation())
    .await
    .unwrap();
```

For a GUI, do not block the main UI thread. Perform work in the framework’s supported background mechanism, then safely update UI state on the required executor.

## Exercise

Write two async functions that each sleep for a different duration and return a number. Run them sequentially, then with `tokio::join!`. Measure elapsed time with `std::time::Instant` and explain why the concurrent version completes near the longer delay rather than the sum.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "05. Declarative and procedural macros",
        tags: "course, rust, macros, macro-rules, derive, procedural",
        order: 2_995_000,
        body: r##"# Code that writes Rust code

A function receives runtime values. A macro receives Rust token trees and expands into Rust syntax before normal type checking. Use a macro when varying syntax or repeated boilerplate is the actual problem.

You already know several macros:

```rust
println!("count = {}", 3);
let values = vec![1, 2, 3];
let label = format!("note-{id}");
```

The `!` marks a macro invocation. Macros can accept a flexible number and shape of tokens, which ordinary functions cannot.

## A declarative `macro_rules!` macro

```rust
macro_rules! make_tags {
    ($($tag:expr),* $(,)?) => {
        vec![$($tag.to_string()),*]
    };
}

let tags = make_tags!["rust", "notes",];
```

Break the matcher apart:

- `macro_rules! make_tags` declares a macro named `make_tags`.
- The outer braces contain one or more matching rules.
- The left side of `=>` is a matcher; the right side is a transcriber.
- `$tag:expr` captures one expression and names it `$tag`.
- `$(` ... `)` creates a repetition.
- The comma after the repetition body is the separator.
- `*` means zero or more repetitions.
- `$(,)?` accepts an optional trailing comma; `?` means zero or one.
- In the expansion, `$($tag.to_string()),*` repeats the method call separated by commas.
- The expansion is a `vec!` expression, so the macro can be used where an expression is expected.

Other common fragment specifiers include:

- `ident` for an identifier.
- `ty` for a type.
- `pat` for a pattern.
- `stmt` for a statement.
- `item` for an item such as a function or struct.
- `tt` for one token tree.
- `path` for a path such as `std::io::Result`.

## Multiple rules

```rust
macro_rules! log_value {
    ($value:expr) => {
        println!("{} = {:?}", stringify!($value), $value);
    };
    ($label:literal, $value:expr) => {
        println!("{} = {:?}", $label, $value);
    };
}
```

The first matching rule is selected. `stringify!` converts tokens to source text without evaluating them. `literal` accepts a literal token such as `"count"`.

## Hygiene and scope

Rust macros are hygienic: names introduced within an expansion generally do not accidentally capture similarly named local variables. Use fully qualified paths in exported macros when possible, and avoid surprising control flow such as a hidden `return`.

To export a declarative macro from a crate:

```rust
#[macro_export]
macro_rules! answer {
    () => { 42 };
}
```

The attribute affects the item that follows it. The `()` matcher accepts no tokens.

## Procedural macros

Procedural macros are Rust functions that accept a `TokenStream` and return a `TokenStream`. They live in a crate configured with:

```toml
[lib]
proc-macro = true
```

There are three forms:

```rust
#[derive(MyTrait)]       // custom derive macro
struct Note;

#[route("/notes")]      // attribute-like macro
fn notes() {}

sql!(SELECT * FROM note); // function-like procedural macro
```

A minimal derive entry point looks like:

```rust
use proc_macro::TokenStream;

#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    // Parse input, build output tokens, and return them.
    input
}
```

- `proc_macro::TokenStream` is the compiler-facing token representation.
- `#[proc_macro_derive(Describe)]` registers the function as a derive named `Describe`.
- The input represents the annotated item.
- Real macros normally parse with `syn`, generate with `quote`, and report errors with spans.

Returning `input` unchanged here is only a structural demonstration; a real derive must generate an implementation and must not duplicate the original item unless intended.

## When not to write a macro

Prefer a function, generic, trait, iterator, or builder when it can express the design. Macro errors can be harder to read, generated code can hide behavior, and procedural macros increase compile time.

## Exercise

Write a `string_map!` declarative macro accepting entries such as `"name" => "Folio"` and producing a `HashMap<String, String>`. Support zero entries and an optional trailing comma. Use `cargo expand` if installed to inspect generated code, but first predict the expansion yourself.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "06. Unsafe Rust",
        tags: "course, rust, unsafe, raw-pointers, ffi, invariants",
        order: 2_994_000,
        body: r##"# A small escape hatch with a large responsibility

`unsafe` does not disable the borrow checker. It permits a small set of operations whose safety the compiler cannot verify. You—the programmer—must uphold the required invariants.

An unsafe block may perform five special operations:

1. Dereference a raw pointer.
2. Call an unsafe function or method.
3. Access or modify a mutable static variable.
4. Implement an unsafe trait.
5. Access fields of a union.

Everything else inside the block is still checked normally.

## Raw pointers

```rust
let mut number = 7_i32;
let shared: *const i32 = &number;
let unique: *mut i32 = &mut number;

unsafe {
    println!("{}", *shared);
    *unique = 8;
}
```

- `*const i32` is a raw pointer intended for reading.
- `*mut i32` is a raw pointer that may write.
- Creating raw pointers is safe; dereferencing them requires `unsafe`.
- `*shared` and `*unique` are dereference expressions.

This tiny example should not be used as a pattern for ordinary code. References are safer. Raw pointers are needed for tasks such as foreign-function interfaces, low-level data structures, and interaction with hardware.

Before dereferencing, you must ensure the pointer is non-null when required, properly aligned, points to initialized memory of the correct type, remains valid for the access, and obeys aliasing rules.

## Unsafe functions

```rust
unsafe fn first_unchecked(values: &[i32]) -> i32 {
    *values.get_unchecked(0)
}

let values = [10, 20];
let first = unsafe { first_unchecked(&values) };
```

The function’s caller must ensure the slice is nonempty. Marking the function `unsafe` means it has a safety contract the compiler cannot check.

Document that contract explicitly:

```rust
/// Returns the first value without bounds checking.
///
/// # Safety
/// `values` must contain at least one element.
unsafe fn first_unchecked(values: &[i32]) -> i32 {
    // SAFETY: The caller guarantees index zero exists.
    unsafe { *values.get_unchecked(0) }
}
```

In modern Rust, an `unsafe fn` body is not automatically a license for every unsafe operation; explicit unsafe blocks make the exact operations visible. Keep blocks as small as practical.

## Build a safe abstraction

Unsafe code is most useful when hidden behind a safe interface whose implementation proves the invariant once:

```rust
fn split_at_mut(values: &mut [i32], middle: usize)
    -> (&mut [i32], &mut [i32])
{
    assert!(middle <= values.len());
    let length = values.len();
    let pointer = values.as_mut_ptr();

    unsafe {
        (
            std::slice::from_raw_parts_mut(pointer, middle),
            std::slice::from_raw_parts_mut(pointer.add(middle), length - middle),
        )
    }
}
```

Why can this be safe?

- `assert!` ensures `middle` is within the allocation.
- `pointer` comes from a valid mutable slice.
- The first result covers indices `0..middle`.
- The second covers `middle..length`.
- Those regions do not overlap, so two mutable slices do not alias.

The standard library already provides `split_at_mut`; this example demonstrates the reasoning, not a replacement.

## Foreign-function interfaces

Calling C commonly requires unsafe declarations:

```rust
unsafe extern "C" {
    fn abs(input: i32) -> i32;
}

let value = unsafe { abs(-3) };
```

- `extern "C"` selects the C application binary interface.
- The declaration promises that a compatible symbol exists at link/run time.
- Rust cannot verify the external implementation, so the call is unsafe.

When passing strings or structs across an FFI boundary, layout, ownership, encoding, allocation, and cleanup rules must be explicitly agreed upon.

## Unsafe traits

```rust
unsafe trait TrustedBuffer {
    fn pointer(&self) -> *const u8;
}
```

An unsafe trait has invariants that implementations must uphold. Implementing it requires `unsafe impl`. `Send` and `Sync` are important real examples; never implement them manually without a rigorous proof.

## Undefined behavior

Undefined behavior means the language makes no promise about the program’s result. It is not merely a predictable crash. Examples include dereferencing a dangling pointer, creating invalid references, data races, or violating a type’s validity requirements.

Tools help:

- Miri interprets Rust and detects many undefined-behavior patterns in tests.
- Sanitizers detect classes of memory and concurrency errors.
- Fuzzers explore large input spaces.
- None replaces a written safety argument.

## Review checklist

For every unsafe block, write down:

- What exact operation requires unsafe?
- Which invariants must be true?
- Where were they established?
- Can safe code violate them later?
- Is the block minimal?
- Is there a safe standard-library alternative?
- Do tests cover boundaries and failure cases?

## Exercise

Write a safe function `get_two_mut(slice, a, b)` returning `Option<(&mut T, &mut T)>`. Return `None` when indices are equal or out of range. First solve it using safe `split_at_mut`; only afterward study how a raw-pointer implementation would prove the same non-aliasing invariant.
"##,
    },
    CourseNote {
        notebook: "advanced-rust-notebook",
        title: "07. Capstone and study plan",
        tags: "course, rust, capstone, concurrency, review",
        order: 2_993_000,
        body: r##"# Combine the tools deliberately

Build a command-line note indexer before adding advanced ideas to Folio. It will scan Markdown files, process them concurrently, and report word counts. Keep each milestone working before moving to the next.

## Milestone 1: safe synchronous core

Define owned data:

```rust
use std::path::PathBuf;

#[derive(Debug)]
struct NoteSummary {
    path: PathBuf,
    title: String,
    words: usize,
}
```

`PathBuf` owns a filesystem path. `usize` is the pointer-sized unsigned integer type commonly used for lengths and indices. Start with a normal function:

```rust
fn summarize(path: PathBuf) -> std::io::Result<NoteSummary> {
    let body = std::fs::read_to_string(&path)?;
    let title = body.lines().next().unwrap_or("Untitled").to_string();
    let words = body.split_whitespace().count();
    Ok(NoteSummary { path, title, words })
}
```

Explain every ownership event: `path` moves into the function and later into the struct; `read_to_string` borrows it; `body` owns file text; `title` creates independent owned text; `?` returns early on I/O error.

## Milestone 2: worker threads and channels

Send paths to workers and summaries back to a collector. Decide whether a channel or shared work queue makes the ownership clearest. Do not begin with `Arc<Mutex<_>>` automatically.

Requirements:

- Join every worker.
- Preserve and report per-file errors rather than panicking.
- Drop all result senders so the receiver loop terminates.
- Compare output with the synchronous implementation.

## Milestone 3: an async variant

Create a separate binary using an async runtime and async filesystem APIs. Limit concurrent open files with a semaphore rather than spawning without limit.

Ask whether async actually helps local disk work on your system. The lesson is measurement and architecture—not assuming async is always faster.

## Milestone 4: a small macro

Write a declarative macro for consistent status messages:

```rust
status!(info, "indexed {} files", count);
status!(error, "{}", error);
```

Expand to ordinary `println!`/`eprintln!` calls. Document accepted syntax and ensure arguments are evaluated only once. If a function is sufficient, write down why the macro’s flexible formatting syntax still justifies it.

## Milestone 5: lifetimes before allocation

Add a parser that returns borrowed pieces from a note:

```rust
struct FrontMatter<'a> {
    title: &'a str,
    tags: Vec<&'a str>,
}
```

The parser’s output must not outlive the input text. Compare this borrowed design with an owned `String` design. Measure only if allocation matters; prefer the clearer API otherwise.

## Milestone 6: study unsafe without forcing it into the app

The indexer probably does not need unsafe Rust. That is a successful design outcome. Put unsafe experiments in a separate crate, run Miri where supported, and never add an unsafe block merely to satisfy the capstone checklist.

## Questions you should now answer

1. Why can a returned reference not outlive its owner?
2. When is `Box<T>` different from `Rc<T>`?
3. Why is `Rc<RefCell<T>>` unsuitable for cross-thread sharing?
4. What do `Send` and `Sync` promise?
5. How does awaiting differ from blocking a thread?
6. Why does an async runtime exist outside the standard library?
7. What problem can a macro solve that a function cannot?
8. What obligations come with an unsafe block?
9. How does a safe wrapper prevent callers from violating an unsafe invariant?

## Applying this to Folio

Use advanced features only where the app’s requirements demand them:

- Background export or indexing may use framework tasks or threads.
- Network sync may benefit from async I/O.
- Shared ownership may appear in UI framework handles, but follow the framework’s established patterns.
- A macro might reduce truly repetitive widget declarations, but a helper function is usually easier to debug.
- SQLite and GPUI already contain carefully reviewed low-level code; Folio itself may need no unsafe blocks.
- Lifetimes become important when APIs return views into stored text, but owned strings can keep application state simpler.

## Graduation checkpoint

You have finished this notebook when you can build the capstone in safe Rust, explain which concurrency model you chose, read the major smart-pointer types without fear, write a small declarative macro, and review an unsafe block by stating its invariant rather than merely saying “it looks correct.”
"##,
    },
];
