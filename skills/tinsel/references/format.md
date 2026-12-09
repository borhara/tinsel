<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::format

On this page: `bytes`, `duration`, `count`, `plural`, `plural_with`, `ago`, `ago_long`, `grouped`, `local_clock`.

Numbers and times the way people say them.

## bytes

`tinsel::format::bytes` · fn

```rust
pub fn bytes(n: u64) -> String
```

`512 B`, `1.1 GB`, `34 MB` (powers of 1000, as disks and networks count).

## duration

`tinsel::format::duration` · fn

```rust
pub fn duration(d: Duration) -> String
```

`340ms`, `4.2s`, `3m07s`, `1h02m`.

## count

`tinsel::format::count` · fn

```rust
pub fn count(n: u64) -> String
```

`999`, `1.2k`, `34k`, `5.6M`.

## plural

`tinsel::format::plural` · fn

```rust
pub fn plural(n: u64, word: &str) -> String
```

`1 file`, `3 files`. For irregular words pass the plural: `plural_with(2, "child", "children")`.

## plural_with

`tinsel::format::plural_with` · fn

```rust
pub fn plural_with(n: u64, one: &str, many: &str) -> String
```

`1 child`, `3 children`: like `plural`, for words that don't just add an s.

## ago

`tinsel::format::ago` · fn

```rust
pub fn ago(d: Duration) -> String
```

`just now`, `5m ago`, `3h ago`, `2d ago`.

## ago_long

`tinsel::format::ago_long` · fn

```rust
pub fn ago_long(d: Duration) -> String
```

`3 minutes ago`, `1 hour ago`, `2 weeks ago`: like `ago`, in words, for a sentence
rather than a column. Under a minute is `just now`.

```rust
use std::time::Duration;

assert_eq!(tinsel::format::ago_long(Duration::from_secs(7_200)), "2 hours ago");
```

## grouped

`tinsel::format::grouped` · fn

```rust
pub fn grouped(n: u64) -> String
```

`1,234,567`: a whole number with its thousands marked off, for counts read in full.

```rust
assert_eq!(tinsel::format::grouped(1_234_567), "1,234,567");
assert_eq!(tinsel::format::grouped(999), "999");
```

## local_clock

`tinsel::format::local_clock` · fn

```rust
pub fn local_clock() -> String
```

The time of day on this computer's clock, in its time zone, as `21:04`: for a clock in
a status bar. Where the time zone can't be found (outside Unix), it's UTC.

```rust
let now = tinsel::format::local_clock();
assert_eq!(now.len(), 5);
assert_eq!(&now[2..3], ":");
```

