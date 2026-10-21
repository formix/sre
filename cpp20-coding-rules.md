# C++20 Coding Standard

## 1. General philosophy

The goal is to produce code that is:

- readable before being clever;
- robust before being optimized;
- simple before being generic;
- maintainable over several years by a team.

When in doubt, choose the solution that is easiest to understand.

---

## 2. Language standard

- Use **C++20**.
- Enable all compiler warnings.
- Compile without warnings.
- Treat warnings as errors.

---

## 3. Variable scope

- Declare a variable as late as possible.
- Declare a variable as close as possible to its first use.
- Limit the scope of variables to what is strictly necessary.

---

## 4. Initialization

- Every variable must be initialized when it is declared.
- Initialize immediately with a valid value.
- Class and struct members are initialized with default member initializers.

Example:

```cpp
i32 count = 0;
const auto id = generate_id();
```

---

## 4.1 Integer types

### Rule

Use the fixed-width types from `<cstdint>`.

### Mandatory project aliases

```cpp
using i8  = std::int8_t;
using i16 = std::int16_t;
using i32 = std::int32_t;
using i64 = std::int64_t;

using u8  = std::uint8_t;
using u16 = std::uint16_t;
using u32 = std::uint32_t;
using u64 = std::uint64_t;
```

### Floating-point types

```cpp
using f32 = float;
using f64 = double;
```

### Avoid

```cpp
short
unsigned short
long
unsigned long
long long
unsigned long long
```

---

## 4.2 Use of the `char` type

### Rule

The `char` type is reserved exclusively for representing characters.

### Correct

```cpp
char c = 'A';
std::string name = "Jean";
```

### Forbidden

```cpp
char flags;
char counter;
char buffer[1024];
```

### Binary data

Use:

```cpp
u8
```

or

```cpp
std::byte
```

### Principle

> `char` represents text.
>
> `u8` represents an 8-bit integer.
>
> `std::byte` represents raw binary data.

---

## 5. Const by default

Every variable that does not change must be declared `const`.

```cpp
const auto user = load_user();
```

---

## 6. Resource management (RAII)

### Definition

**RAII** (*Resource Acquisition Is Initialization*) is the principle that:

> A resource is acquired when an object is constructed and released automatically when it is destroyed.

The lifetime of the resource must be identical to the lifetime of the object that owns it.

### Resources covered

- memory;
- files;
- network sockets;
- mutexes;
- connections;
- system handles.

### Rule

Every resource must be managed by a RAII object.

### Examples

```cpp
std::ifstream file("data.txt");
```

```cpp
std::scoped_lock lock(mutex);
```

```cpp
auto object = std::make_unique<MyObject>();
```

### Forbidden

```cpp
new
delete
malloc
free
```

unless a documented exception applies.

### Rule of thumb

When the code contains:

```cpp
open / close
lock / unlock
new / delete
malloc / free
```

look for a RAII solution first.

---

## 7. Memory ownership

### Prefer

```cpp
std::unique_ptr<T>
```

### Use only when necessary

```cpp
std::shared_ptr<T>
```

### Non-owning references

```cpp
T&
const T&
T*
```

---

## 8. Containers

Prefer:

```cpp
std::vector
std::array
std::string
std::map
std::unordered_map
```

Avoid raw arrays.

---

## 9. Function parameters

Read-only:

```cpp
void process(const User& user);
```

Character string:

```cpp
void print(std::string_view text);
```

Collection:

```cpp
void process(std::span<const Item> items);
```

---

## 10. Value types

Favor simple value types.

```cpp
struct Point
{
    f64 x = 0.0;
    f64 y = 0.0;
};
```

---

## 11. Inheritance

### Rule

Prefer composition.

### Allowed inheritance

- polymorphic interfaces;
- obvious "is-a" relationships.

### Forbidden

- multiple inheritance with state;
- deep hierarchies.

---

## 12. Composition

Composition is the preferred mechanism for reuse.

```cpp
class Database
{
private:
    Connection connection;
};
```

---

## 13. Error handling

When a value may be absent and the caller does not need to know why, return:

```cpp
std::optional<T>
```

When the caller needs to know why an operation failed, return a `std::error_code`, or a project-defined result type that carries either the value or the error.

Use exceptions only for exceptional errors.

---

## 14. Use of `auto`

Use `auto` when the type is obvious.

```cpp
auto ptr = std::make_unique<User>();
```

Readability comes first.

---

## 15. Templates

Use templates for simple genericity.

Constrain templates with concepts instead of SFINAE (`std::enable_if`).

```cpp
template <std::integral T>
T clamp_to_zero(T value);
```

Avoid complex metaprogramming.

---

## 16. Loops

Prefer:

```cpp
for (const auto& item : items)
{
    process(item);
}
```

---

## 17. Functions

A function must:

- do one thing only;
- have an explicit name;
- limit side effects.

---

## 18. Features to avoid

```cpp
goto
union
reinterpret_cast
dynamic_cast
volatile
```

Alternatives:

- instead of `union`, use `std::variant`;
- instead of `reinterpret_cast` to reread an object's bytes as another type, use `std::bit_cast`.

Complex macros are forbidden.

---

## 19. Recommended standard library

```txt
<cstdint>
<cstddef>
<string>
<string_view>
<vector>
<array>
<map>
<unordered_map>
<set>
<unordered_set>
<memory>
<optional>
<variant>
<system_error>
<span>
<concepts>
<bit>
<algorithm>
<ranges>
<chrono>
<filesystem>
<thread>
<mutex>
<condition_variable>
```

---

## 20. Motto

> Initialize immediately, limit scope, use RAII, favor composition, make types explicit, and write obvious code.
