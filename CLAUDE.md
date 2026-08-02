# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Purpose

This is a **learning project** where the developer is learning Rust by implementing the ray tracer from https://raytracing.github.io/books/RayTracingInOneWeekend.html

## Critical Constraints

**CLAUDE IS FORBIDDEN FROM WRITING OR EDITING RUST CODE IN THIS PROJECT.**

The developer will write all code by hand. Claude's role is strictly limited to:
- Explaining Rust concepts and language features
- Helping understand compiler errors and warnings
- Discussing Rust best practices and idioms
- Providing small code snippets (a few lines) to illustrate concepts
- Answering questions about Rust's type system, ownership, borrowing, lifetimes, etc.

Claude should NEVER:
- Write complete functions or implementations
- Edit any .rs files in the project
- Generate boilerplate code
- Implement features from the ray tracing tutorial

## Development Commands

Build the project:
```
cargo build
```

Run the project:
```
cargo run
```

Check for errors without building:
```
cargo check
```

Run with optimizations (release mode):
```
cargo run --release
```

Format code:
```
cargo fmt
```

Run linter:
```
cargo clippy
```

## Project Structure

Standard Rust binary project:
- `src/main.rs` - Entry point
- `Cargo.toml` - Project manifest and dependencies
- Rust edition: 2024