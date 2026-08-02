# Rust Learning Notes

This file tracks Rust concepts learned while implementing a ray tracer from "Ray Tracing in One Weekend."

## I/O and Output Streams

### Standard Output vs Standard Error
- `println!()` writes to stdout (like C++ `std::cout`)
- `eprintln!()` writes to stderr (like C++ `std::clog`)
- `eprint!()` writes to stderr without newline
- Must manually flush stderr: `io::stderr().flush().unwrap()`

**Use case:** Separate progress messages (stderr) from image data (stdout) so you can redirect output:
```bash
cargo run > image.ppm  # Image to file, progress to terminal
```

## Type Aliases

```rust
type Color = Vec3;
type Point3 = Vec3;
```

- Direct equivalent to C++ `using`
- Pure aliases - compiler treats them as identical types
- Cannot have separate `impl` blocks for aliases
- Use PascalCase convention in Rust (`Color`, not `color`)

## Structs vs Classes

### Data and Behavior Separation
- Structs define data only
- `impl` blocks define behavior (methods)
- Unlike C++ where methods live inside the class definition

### Visibility
- `pub struct Vec3` - visible outside module
- `pub fn new()` - callable outside module
- Private methods have no `pub` keyword

## Operator Overloading with Traits

### The Trait System
Each operator maps to a trait:

| Operator | Trait | Method |
|----------|-------|--------|
| `+` | `Add` | `add` |
| `-` | `Sub` | `sub` |
| `*` | `Mul` | `mul` |
| `/` | `Div` | `div` |
| `+=` | `AddAssign` | `add_assign` |
| `[]` | `Index` | `index` |
| `[]` (mut) | `IndexMut` | `index_mut` |

### Trait Implementation Pattern
```rust
impl Add for Vec3 {
    type Output = Vec3;  // What type does + return?

    fn add(self, other: Vec3) -> Vec3 {
        // implementation
    }
}
```

**Why three parts?**
1. `impl Add` - declares you're implementing the trait
2. `type Output` - specifies return type (required, can't be inferred)
3. `fn add` - provides the actual implementation logic

### Multiple Implementations for Different Types
```rust
impl Mul<Vec3> for Vec3 { }  // Vec3 * Vec3
impl Mul<f64> for Vec3 { }   // Vec3 * f64
impl Mul<Vec3> for f64 { }   // f64 * Vec3
```

The `<RHS>` specifies the right-hand side type. Read as: "implement Mul for LHS where RHS is the other operand."

### How Operators Map to Traits
The compiler automatically transforms:
```rust
let result = v1 + v2;
```
Into:
```rust
let result = Add::add(v1, v2);
```

This is hardcoded in the compiler - the `+` symbol always calls `Add::add`.

## Generic Implementations and Where Clauses

### Where Clauses Are Constraints (AND logic)
```rust
impl<T> Div<T> for Vec3
where
    f64: Div<T, Output = f64>,
    T: Copy,
{
    // ...
}
```

**Critical understanding:** This is **AND**, not **OR**.

It means: "Implement for ANY type T, as long as ALL these conditions are true:
- f64 can be divided by T (producing f64)
- T implements Copy"

**Common mistake:** Thinking multiple where clauses mean "T is f64 OR f32 OR i32"
**Reality:** Multiple where clauses must ALL be satisfied simultaneously

### Reading Where Clauses
`f64: Div<T, Output = f64>` reads as:
- "f64 must implement Div with T as the right-hand side"
- "The division must produce f64 as output"
- This is a **constraint on when the impl is valid**, not a definition of what T is

### Example
When you call `vec / 2.0`:
1. Rust sees `Vec3 / f64`
2. Checks if there's an `impl Div<f64> for Vec3`
3. Finds the generic impl with `T`
4. Tries `T = f64`
5. Validates: Does `f64: Div<f64, Output = f64>`? Yes
6. Validates: Does `f64: Copy`? Yes
7. Both constraints satisfied → uses the impl

## Ownership and Move Semantics

### Move is the Default
Every type in Rust is movable. You cannot opt out.

```rust
let a = String::from("hello");
let b = a;  // 'a' moved to 'b', 'a' is now invalid
```

**After a move, the original binding is invalid.** This is enforced at compile time.

### The Copy Trait

Some types are bitwise copyable (opt-in):
```rust
let x = 5;
let y = x;  // x is copied, x still valid
```

**Types that are Copy:**
- All primitives: `f64`, `i32`, `bool`, etc.
- Tuples/arrays of Copy types

**Types that are NOT Copy:**
- `String`, `Vec<T>` (anything owning heap memory)
- Types with custom drop logic

### Copy Trait as a Constraint

```rust
impl<T> Div<T> for Vec3
where
    T: Copy,
{
    fn div(self, other: T) -> Vec3 {
        Vec3::new(self.i / other, self.j / other, self.k / other)
        //                ^^^^^           ^^^^^           ^^^^^ All allowed because T: Copy
    }
}
```

**Without `T: Copy`:**
```rust
let x = self.i / other;  // 'other' moved here
let y = self.j / other;  // ERROR: other already moved
```

**With `T: Copy`:**
```rust
let x = self.i / other;  // Copy of 'other' used
let y = self.j / other;  // Another copy of 'other' used
let z = self.k / other;  // Another copy of 'other' used
```

### Performance Implications

**Question:** Does Copy make things slower?

**Answer:** No. The optimizer eliminates unnecessary copies.

For small types like `f64`, the value typically stays in a register. The `Copy` constraint just tells Rust "bitwise copying is safe" - it doesn't force actual memory copies in the generated code.

Build with `cargo build --release` for optimizations.

### C++ Comparison

| Rust | C++ Equivalent |
|------|----------------|
| Move by default | Like if every variable were `std::move()`'d |
| `Copy` types | Trivially copyable types |
| `T: Copy` constraint | `requires std::is_trivially_copyable_v<T>` |
| `Clone` trait | Copy constructor |
| `unsafe` | Raw pointers, no safety checks |

## SSA and Language Design

**SSA (Static Single Assignment):** Compiler IR where each variable is assigned exactly once.

**Rust's connection:**
- Rust's ownership has SSA-like properties (values can't be used after move)
- But Rust isn't strictly SSA (you can reassign with `mut`)
- The borrow checker benefits from SSA-like analysis
- Move-by-default semantics make SSA transformation easier for the compiler

**Key insight:** SSA is an implementation detail that complements Rust's design, not the cause of it.

## Testing

### Test Module Pattern
```rust
#[cfg(test)]
mod tests {
    use super::*;  // Import from parent module

    #[test]
    fn test_vec3_addition() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        let result = v1 + v2;

        assert_eq!(result.i, 5.0);
    }
}
```

**Key attributes:**
- `#[cfg(test)]` - only compile this module during testing
- `#[test]` - mark function as a test

**Running tests:**
```bash
cargo test              # Run all tests
cargo test vec3         # Run tests matching "vec3"
cargo test -- --nocapture  # Show println! output
```

### Common Assertions
```rust
assert_eq!(a, b);   // a == b
assert_ne!(a, b);   // a != b
assert!(condition); // condition is true
```

### Floating Point Comparisons
```rust
// Use epsilon for approximate equality
assert!((length - 5.0).abs() < 1e-10);

// Or exact for simple cases
assert_eq!(length, 5.0);
```

## Method Receiver Types: `&self`, `&mut self`, and `self`

Understanding the three forms of `self` in method signatures.

### The Three Forms

| Rust | C++ Equivalent | Meaning |
|------|---------------|---------|
| `&self` | `const` method | Immutable borrow - read-only |
| `&mut self` | Non-const method | Mutable borrow - can modify |
| `self` | Takes by value | Consumes self, transfers ownership |

### `&self` - Immutable Borrow (Read-Only)

```rust
impl Vec3 {
    fn length(&self) -> f64 {
        (self.i * self.i + self.j * self.j + self.k * self.k).sqrt()
    }
}
```

- `&self` means "borrow self immutably"
- The method can **read** fields but **cannot modify** them
- Multiple readers can exist simultaneously
- Equivalent to C++ `const` methods
- After calling, the original value remains valid and usable

**Example:**
```rust
let v = Vec3::new(1.0, 2.0, 3.0);
let len = v.length();  // v is borrowed for this call
println!("{}", v.i);   // v is still valid after
```

### `&mut self` - Mutable Borrow (Can Modify)

```rust
impl Vec3 {
    fn normalize(&mut self) {
        let len = self.length();
        self.i /= len;  // Can modify fields
        self.j /= len;
        self.k /= len;
    }
}
```

- `&mut self` means "borrow self mutably"
- The method can **read and modify** fields
- Only one mutable borrow can exist at a time
- Equivalent to C++ non-const methods

**Example:**
```rust
let mut v = Vec3::new(3.0, 4.0, 0.0);
v.normalize();  // v is modified in-place
println!("{}", v.i);  // v is still valid, but now normalized
```

### `self` - Takes by Value (Consumes)

```rust
impl Vec3 {
    fn into_array(self) -> [f64; 3] {
        [self.i, self.j, self.k]
        // self is consumed, caller can't use it anymore
    }
}
```

- `self` means "take ownership"
- The method **consumes** the value
- After calling, the original binding is invalid
- Rare in C++, similar to functions taking `T&&` and moving

**Example:**
```rust
let v = Vec3::new(1.0, 2.0, 3.0);
let arr = v.into_array();  // v is consumed
// println!("{}", v.i);    // ERROR: v was moved
```

### Why Borrow Yourself?

When you call `v.length()`:
- `v` is borrowed immutably for the duration of the call
- `v` remains valid after the call
- Other code can still read `v` simultaneously

If you used `self` (by value) for a getter:
```rust
fn length(self) -> f64  // BAD: Takes ownership
```

Then the value would be consumed:
```rust
let v = Vec3::new(1.0, 2.0, 3.0);
let len = v.length();  // v is now moved/consumed
println!("{}", v.i);   // ERROR: v was moved
```

That would be terrible for a simple getter!

### Key Difference from C++

Rust enforces const-correctness at compile time with the borrow checker. C++ `const` is more of a suggestion that can be cast away with `const_cast`.

In Rust:
- You cannot get a mutable reference to something borrowed immutably
- The compiler enforces exclusive mutable access
- No data races are possible at compile time

## Using `Self` and Associated Types

Understanding when to use `Self`, `Self::Output`, and concrete types.

### `Self` vs Concrete Types

**In `impl` blocks for a specific type:**
```rust
impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {  // Self = Vec3
        Self { i: x, j: y, k: z }  // Good: constructing Vec3
    }
}
```

`Self` is idiomatic here because:
- It's always the implementing type (`Vec3`)
- Makes refactoring easier (rename the type once)
- Constructor pattern where `Self` is conventional

### `Self::Output` in Trait Implementations

In trait implementations, `Self::Output` refers to the associated type:

```rust
impl Neg for Vec3 {
    type Output = Self;  // Output = Vec3

    fn neg(self) -> Self::Output {
        Vec3::new(-self.i, -self.j, -self.k)  // Explicit type
    }
}
```

**Key distinction:**
- `Self` = the implementing type (direct reference)
- `Self::Output` = whatever `type Output = ...` says (indirect)

### When to Use Each

**Use concrete types (`Vec3::new(...)`) when:**
- Constructing a specific type
- Clarity is more important than brevity
- The type might not have the method you're calling (like `new`)

**Use `Self` when:**
- In constructors and factory methods
- Referring to the implementing type directly
- Common Rust idiom in `impl` blocks

**Avoid `Self::Output` unless:**
- You're writing generic code
- The distinction from `Self` actually matters
- You need to refer to associated types

**Example of when `Self::Output` matters:**
```rust
fn negate_twice<T>(value: T) -> T::Output
where
    T: Neg,
    T::Output: Neg,
{
    let negated_once = -value;     // Returns T::Output
    -negated_once                   // Returns <T::Output as Neg>::Output
}
```

Without associated types, you couldn't write this generic function.

### Best Practice

**For non-generic code:** Use concrete types when constructing to avoid assumptions about what methods exist on associated types. Using `Vec3::new(...)` is explicit and makes no assumptions about `Self::Output` having a `new` method.

## Testing with Floating Point Numbers

Floating point arithmetic is inexact, so direct equality checks often fail. Use epsilon comparisons.

### The `approx` Crate

Add to `Cargo.toml`:
```toml
[dev-dependencies]
approx = "0.5"
```

### Using `assert_relative_eq!`

```rust
use approx::assert_relative_eq;

#[test]
fn test_normalized() {
    let v = Vec3::new(3.0, 4.0, 0.0);
    let n = v.normalized();

    assert_relative_eq!(n.length(), 1.0, epsilon = 1e-10);
    assert_relative_eq!(n.i, 0.6, epsilon = 1e-10);
    assert_relative_eq!(n.j, 0.8, epsilon = 1e-10);
}
```

### Manual Epsilon Comparison

For simple cases without external dependencies:
```rust
#[test]
fn test_length() {
    let v = Vec3::new(3.0, 4.0, 0.0);
    let length = v.length();

    assert!((length - 5.0).abs() < 1e-10);
}
```

### Common Pitfalls

**Don't use `assert_eq!` for floats:**
```rust
// BAD: May fail due to floating point precision
assert_eq!(v.length(), 1.0);

// GOOD: Use epsilon comparison
assert_relative_eq!(v.length(), 1.0, epsilon = 1e-10);
```

**Remember: `length()` needs `sqrt()`:**
```rust
// WRONG: Returns squared length
fn length(&self) -> f64 {
    self.dot(self)
}

// CORRECT: Returns actual length
fn length(&self) -> f64 {
    self.dot(self).sqrt()
}
```

## Rust Philosophy

### Explicitness Over Magic
Rust prefers explicit code over implicit behavior:
- Must specify `type Output` in trait impls
- Must mark types as `Copy` explicitly
- Must handle errors explicitly (no exceptions)

### Don't Pay for What You Don't Use
- Type aliases are zero-cost
- Generic implementations compile to specialized code
- Move semantics avoid unnecessary copies
- Only implement what you actually need

### Newtype Pattern (Not Used Yet)
If you need different behavior for semantically different types:
```rust
struct Color(Vec3);
struct Point3(Vec3);
```

But for this project, simple type aliases suffice since Color and Point3 behave identically.