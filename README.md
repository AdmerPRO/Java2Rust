# Java2Rust

A simple converter from a supported subset of Java to Rust, written in Rust without external dependencies.

## Usage

Requires a Rust toolchain supporting edition 2024 and `rustfmt` (`rustup component add rustfmt`).

Generated code is automatically formatted with `rustfmt` before saving. If formatting fails, the program reports an error without writing the output.

Save Rust code next to the Java source (creates `test_java_code/BasicsJava.rs` without printing the code to standard output):

```sh
cargo run -- --file test_java_code/BasicsJava.java
```

Choose an output path, compile, and run:

```sh
cargo run -- --file test_java_code/BasicsJava.java --output /tmp/basics.rs
rustc /tmp/basics.rs -o /tmp/basics
/tmp/basics
```

Output: `Hello World!`

## Multifile projects

Translate the basic multifile example:

```sh
cargo run -- --project test_java_code/multifile_projects/BasicMultifile
cargo run --manifest-path test_java_code/multifile_projects/BasicMultifile/Cargo.toml
```

Java sources and the generated Rust project share one directory:

```text
test_java_code/multifile_projects/BasicMultifile/
├── Cargo.toml
├── com/admerpro/test_multifile/
│   ├── Main.java
│   ├── FirstMultifile.java
│   └── SecondMutlifile.java
└── src/
    ├── main.rs
    └── com/
        ├── mod.rs
        └── admerpro/
            ├── mod.rs
            └── test_multifile/
                ├── mod.rs
                ├── main.rs
                ├── first_multifile.rs
                └── second_mutlifile.rs
```

All three Java files declare `package com.admerpro.test_multifile;`. The requested `SecondMutlifile` spelling is preserved.

The entry point in `src/main.rs` imports `com::admerpro::test_multifile::Main` and calls `Main::main()`. Each class becomes a struct with associated functions in its own module. Calls such as `FirstMultifile.calculate(21)` are linked to the other class's Rust implementation.

`--project` recursively collects Java files from one project directory. Currently all classes must use the same nonempty package, and the entry class must be `Main` with a non-private `static void main(String[] args)`. Calls between classes support the existing primitive and string types; private methods remain private. Overloading and imports are unsupported. Method argument types and counts are checked for qualified calls between project classes.

By default, the Cargo manifest and Rust `src/` directory are generated directly inside the input project directory, alongside its Java sources. Override it with `--output <project-directory>`. All classes are translated and formatted before files are written; existing generated files are overwritten. Files no longer generated are not removed automatically.

The multifile integration test compares the generated project against the saved Rust files and runs it through Cargo. Invalid project tests check that translation errors do not create an output directory.

## Supported features

- One class per Java file with an optional `package` declaration in single-file mode.
- Multiple classes in one package with static calls between files in project mode.
- `//` and `/* ... */` comments are preserved. Comments within expressions may move before the statement, and trailing comments may move to a separate line.
- `package com.admerpro.test;` produces a `// com/admerpro/test/` comment at the beginning of the output.
- A class becomes a `struct` with the same name, and its `static` methods go into an `impl` block.
- Java's `main` becomes an associated function; a separate Rust entry point calls `ClassName::main()`.
- Calls to methods in the same class use `Self::method()`.
- Types: `int`, `boolean`, `String`, and the `void` return type.
- Initialized local variables, method parameters, method calls, and `return`.
- Assignments: `=`, `+=`, `-=`, and standalone `i++` and `i--` statements.
- Arithmetic and logical operators, numeric comparisons, parentheses, and operator precedence.
- String concatenation with `+`, `System.out.print`, and `System.out.println`.
- `if` / `else if` / `else`, `while`, `do ... while`, and nested blocks.
- Classic `for (initialization; condition; update)` loops, including empty clauses.
- `break` and `continue` in loops, including nested loops. A `continue` still runs a `for` loop's update or checks a `do ... while` loop's condition.
- Prefix and postfix increment/decrement as standalone statements or `for` updates.
- Control-flow conditions must have type `boolean`.

Example:

```java
public class Example {
    public static void main(String[] args) {
        int n = 3;
        while (n > 0) {
            System.out.println("Counter: " + n);
            n--;
        }
    }
}
```

## Limitations

This is a starting point for a transpiler, rather than a complete Java compiler. Unsupported features include objects, class fields, inheritance, constructors, imports, method overloading, arrays (including reading `args`), enhanced for-each loops, comma-separated `for` initializers/updates, labeled jumps, `switch`, exceptions, `null`, `char`, floating-point types, and Java libraries. These require further implementation and generally produce translation errors.

The parser expects valid Java source and does not provide complete type checking. Compile the generated code with `rustc`; some invalid programs will only be detected at that stage. Arithmetic uses Rust operators, so overflow behavior does not fully match Java. Strings are cloned when read to support simple assignments and argument passing with Rust ownership rules. String comparisons are rejected because Java and Rust have different comparison semantics.

Errors are written to stderr with a nonzero exit code. Translation must succeed before the output file is written. By default, output is saved next to the source with the `.rs` extension; `--output` overrides the path. An existing output file will be overwritten.

## Verification

```sh
cargo test
cargo clippy -- -D warnings
```

Tests compile generated Rust with `rustc`, run it, and compare the output. They also cover comment preservation, formatting, unsupported syntax, and incomplete input.

## Examples and snapshots

`test_java_code/ControlFlow.java` demonstrates conditions, loops, `break`, and `continue`.

`test_java_code/Variables.java` exercises integer, boolean, and string declarations, assignments, string copies, and labeled output such as `"a = " + a`. In Java, braces in `"a = {} " + a` are literal characters, so this prints `a = {} 10` when `a` is 10.

Each standalone `.java` example has a saved `.rs` snapshot next to it. Integration tests run the CLI on temporary copies and compare the generated files byte for byte with these snapshots. They also verify that no generated code is printed to stdout. Tests never update the snapshots automatically.

After an intentional change to generated code, regenerate the affected snapshot and review its diff before running the tests:

```sh
cargo run -- --file test_java_code/BasicsJava.java
cargo run -- --file test_java_code/Variables.java
cargo run -- --file test_java_code/ControlFlow.java
cargo test --locked --all-targets
```

GitHub Actions runs formatting, Clippy, spelling checks with typos, `cargo check`, a release build, and the tests on pushes and pull requests. The workflow can also be started manually.

## License

Licensed under the GNU General Public License v3.0 only. See [LICENSE](LICENSE) for the full text.

## Project structure

- `src/main.rs`: program entry point and exit status.
- `src/cli.rs`: command-line arguments and file input/output.
- `src/lexer.rs`: tokenization and comment collection.
- `src/parser/mod.rs`: class and method translation, parser state, and shared parsing helpers.
- `src/parser/declarations.rs`: project class and method declarations.
- `src/parser/statements.rs`: blocks, declarations, assignments, and control flow.
- `src/parser/control_flow.rs`: conditions, loops, and jump targets.
- `src/parser/expressions.rs`: expressions, operators, and method calls.
- `src/types.rs`: supported types and translated expression representation.
- `src/formatter.rs`: generated Rust formatting through `rustfmt`.
- `src/project.rs`: source discovery, package modules, and Cargo project generation.
- `src/tests.rs` and `src/tests/`: translation and execution tests.
- `tests/snapshots.rs`: CLI integration tests comparing saved output files.
- `tests/multifile.rs`: project snapshots, execution, and invalid project tests.
- `test_java_code/`: Java examples and standalone Rust snapshots.
- `test_java_code/multifile_projects/`: each example contains both its Java sources and generated Cargo project.
