<!-- written by tests/skill.rs from src/bin/tinsel/reference.md: don't edit it by hand -->

# tinsel::image

On this page: `Image`, `Format`, `Protocol`, `Support`, `support`, `with_support`.

Pictures shown at the terminal's full resolution, through kitty's graphics protocol or
iTerm2's inline images. A terminal that speaks neither can't show them at all: there's
no blocky stand-in, so an app asks `support` first and says so instead.

An app puts a picture in an area of its frame with `Frame::image`; the run loop sends
it, fitted to the area and keeping its shape, and takes it away once a frame no longer
has it. A picture sits above the text, so nothing else should be drawn where it goes.

iTerm2 reads PNG, JPEG and GIF files itself. kitty's protocol takes PNG files as they
are, and JPEG and GIF as pixels, which the `decode` feature decodes in tinsel, shrunk to
no bigger than the screen.

`Frame::image`: crate::app::Frame::image

## Image

`tinsel::image::Image` · struct

```rust
pub struct Image
```

An image file's bytes, with its format and size read from its header. The terminal
decodes it, except where kitty is sent a JPEG or GIF, which the `decode` feature turns
into pixels first.

**Methods**

```rust
pub fn new(bytes: Vec<u8>) -> Result<Image, String>
```

The image in `bytes`, or why it isn't one tinsel knows.

**Errors**

Why `bytes` aren't a PNG, JPEG or GIF tinsel can read the size of, in words.

```rust
use tinsel::image::{Format, Image};

let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
png.extend([0, 0, 0, 3, 0, 0, 0, 2]);
let image = Image::new(png).unwrap();
assert_eq!((image.format(), image.width(), image.height()), (Format::Png, 3, 2));
assert!(Image::new(b"hello".to_vec()).is_err());
```

```rust
pub fn pending(&self) -> bool
```

Whether it's still being decoded on another thread, as a big JPEG or GIF is the first
time kitty is to show it. Until it's done the run loop holds it back, so an app can
show something else there meanwhile; something that moves, so the next frame comes.

```rust
pub fn looks_like(bytes: &[u8]) -> bool
```

Whether `bytes` start the way an image tinsel knows does, as a cheap test before
reading all of a file.

```rust
pub fn format(&self) -> Format
```

What kind of file it is.

```rust
pub fn width(&self) -> u32
```

How wide it is, in pixels, turned the way it's meant to be seen.

```rust
pub fn height(&self) -> u32
```

How tall it is, in pixels, turned the way it's meant to be seen.

## Format

`tinsel::image::Format` · enum

```rust
pub enum Format
```

The kinds of image file `Image::new` knows.

**Variants**

```rust
Png,
```

Portable Network Graphics.

```rust
Jpeg,
```

JPEG.

```rust
Gif,
```

GIF, of which terminals show the first frame.

**Methods**

```rust
pub fn name(self) -> &'static str
```

Its usual name, as in PNG.

## Protocol

`tinsel::image::Protocol` · enum

```rust
pub enum Protocol
```

How the terminal shows pictures, if it does.

**Variants**

```rust
Kitty,
```

kitty's graphics protocol: kitty, Ghostty and Konsole. It takes PNG as it is, and
JPEG and GIF as pixels with the `decode` feature.

```rust
Iterm,
```

iTerm2's inline images: iTerm2 and WezTerm. The terminal reads PNG, JPEG and GIF.

**Methods**

```rust
pub fn shows(self, format: Format) -> bool
```

Whether this protocol can show `format` without tinsel decoding it.

## Support

`tinsel::image::Support` · enum

```rust
pub enum Support
```

Whether, and how, this terminal can show pictures.

**Variants**

```rust
Yes(Protocol),
```

It can, this way.

```rust
No,
```

It can't: no protocol tinsel knows, or a multiplexer like tmux in the way.

**Methods**

```rust
pub fn check(self, image: &Image) -> Result<Protocol, String>
```

Whether it can show `image`, or why not, in words for the app to show instead.

**Errors**

Why not: the terminal shows no pictures, or not ones in this format.

```rust
use tinsel::image::{Protocol, Support};

assert!(Support::No.check_format(tinsel::image::Format::Png).unwrap_err().contains("can't show"));
assert!(Support::Yes(Protocol::Iterm).check_format(tinsel::image::Format::Jpeg).is_ok());
```

```rust
pub fn check_format(self, format: Format) -> Result<Protocol, String>
```

`check`, for a format.

**Errors**

As `check`'s.

## support

`tinsel::image::support` · fn

```rust
pub fn support() -> Support
```

Whether, and how, the terminal tinsel runs in can show pictures, going by its environment.
`TINSEL_IMAGES=kitty`, `iterm` or `none` decides it instead.

## with_support

`tinsel::image::with_support` · fn

```rust
pub fn with_support<T>(s: Support, f: impl FnOnce() -> T) -> T
```

Runs `f` as if the terminal's support were `s`, for tests.

