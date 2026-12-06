# Changelog

## [Unreleased]

## [1.4.0](https://github.com/borhara/tinsel/compare/v1.3.0...v1.4.0) - 2026-12-06

### Added

- *(app)* Palette::fade(false) leaves the screen behind it as it is
- *(app)* Menu and Palette take a background, highlight, accent, title and footer of their own
- *(app)* Menu::max_rows scrolls a long menu with a scrollbar, as a screen too short for it does
- *(app)* a menu marks its highlighted item with ›, so it shows without colour
- *(app)* Menu::set_highlighted highlights an item from outside, as an undo list does the state you're in
- *(prompt)* Date::unix_days and Date::from_unix_days turn a day into a number and back, to count between or group by
- *(prompt)* Answers::has says whether a form asked a question, for one asked only sometimes
- tinsel::keys has Key, Mods and NamedKey in every build, for scripting prompts without the app feature
- *(app)* Frame::animate_fps asks for ambient frames, since the other _at methods take a time; animate_at is deprecated
- Table::highlight_row marks a row, since highlight colours text everywhere else; highlight is deprecated
- Code::highlight_line marks a line, since highlight colours text everywhere else; highlight is deprecated
- *(app)* Tabs::tab_at says which tab a click lands on, named like Grid::row_at; at is deprecated
- *(app)* Radio::option_at says which option a click lands on, named like Grid::row_at; at is deprecated
- *(app)* Dropdown::set_focused, named like its other setters; focus is deprecated
- *(app)* TextArea::set_focused, named like its other setters; focus is deprecated
- *(app)* TextInput::set_focused, named like its other setters; focus is deprecated
- an app feature, on by default, for tinsel::app and tinsel::anim; with it off, prompts still script keys from tinsel::app
- a prompt feature, on by default, for tinsel::prompt's questions
- a cli feature, on by default, for Cli, Help and tab completion
- a live feature, on by default, for Live and the step history, notifications and focus watching only it uses
- an image feature, on by default, that leaves pictures out of builds that turn it off
- *(cli)* tinsel widgets has a forms tab for Focus, Checkbox, Radio and Dropdown, and a menus tab for MenuBar, Menu and Palette
- *(app)* Palette, everything an app can do found by typing a few letters of it, with each one's key beside it
- *(app)* Dropdown, one of a list shown as its choice, that drops the list down to choose from
- *(app)* Menu and MenuBar, a list that pops up where it's asked for and a bar of them along the top, with hints, greyed-out items and rules
- *(app)* Checkbox and Radio, a box to tick and one of a few options, for forms in apps
- *(app)* Focus, which part of an app has the keys, moved along with Tab and Shift-Tab
- *(cli)* Cli::completions writes tab completion for bash, zsh and fish from the same description, with paths for <FILE> and <DIR>
- *(app)* Pen, Spans, Frame::print_in, print_spans and put, for widgets of your own to draw straight into cells as tinsel's do
- *(app)* apps speak the kitty keyboard protocol, so Ctrl-I, Ctrl-Shift-a and Shift-Enter come through as themselves, with Key::Chord for the new combinations
- *(cli)* tinsel widgets --inline shows the gallery below the prompt, with [ ] to move the line
- *(app)* run_inline, an app in a few rows below the prompt that leaves its last frame in the scrollback
- *(cli)* tinsel widgets, a full-screen gallery of the app widgets with a tab for each to try
- *(cli)* tinsel prompts opens with an intro and closes with an outro, and asks with a slider, a toggle and a rank
- *(prompt)* intro and outro, a rail down the side of a set of questions from a title to a last word
- *(prompt)* a Form takes toggles, sliders and ranks, with Answers::number and Answers::order
- *(prompt)* rank, options put in order by picking one up and carrying it
- *(prompt)* slider, a whole number picked by sliding a knob along a bar
- *(prompt)* toggle, yes or no as a switch with a word either side, flipped with ←→ or Space
- *(app)* Split, two panes side by side or stacked with a line the mouse drags between them
- *(app)* FilePicker, folders and files to move through and narrow down by typing, read only as they're opened
- *(app)* Calendar, a month to move through with days marked in colours of their own, and Date's add_days, add_months and weekday
- *(app)* Pages, a dot for each page or 3 / 12, with count and items to split a list
- *(app)* Stopwatch and Timer, counting on the app's clock and asking for frames only as their reading changes
- *(app)* Canvas, for lines, paths, circles, boxes and points drawn in braille in units of your own
- *(app)* TreeView, a tree to move through with branches that open and close, and Tree's label, children and get
- *(cli)* tinsel showcase spinners shows all 29, three to a row, and --spinner takes any of them
- *(spinners)* 22 more spinners, the classics in tinsel's colours with ASCII of their own, and Spinner::custom for your own frames

### Fixed

- notify doesn't wait for osascript in macOS Terminal, which held up the program's exit
- step timings forget a step that hasn't run in 50 saves, so labels with build numbers don't pile up
- *(cli)* an argument that isn't valid UTF-8 is a NotUtf8 error, rather than read with its bytes replaced
- Block::page runs $PAGER through the shell, as git does, so a quoted path or arguments work
- Ctrl-C in the pager reaches less, rather than ending the program under it
- Table::sort_by reads durations like 1m05s whole, and a bare B as billions unless the column has byte sizes
- *(cli)* words after -- are arguments, even one named like a subcommand
- *(cli)* a program's flags work in subcommands of subcommands, not just one level down
- *(cli)* tinsel docs' API reference gives the signatures of the methods Select, MultiSelect and Dropdown get from a macro, not the macro's name
- *(app)* Date is in app too, so a program built with only the app feature can make the day a Calendar shows
- *(app)* on Windows, Ctrl-C while an app is suspended reaches the command it runs and leaves the app alone
- *(app)* a Grid cell with newlines or tabs stays on its row's line instead of pushing the rows after it out of view
- *(glyphs)* a middle dot goes out as . with ASCII glyphs, so sparkle never draws it wide

### Other

- *(app)* give the ambient frames test more time so it stops flaking on CI
- test on macos too on the github mirror
- *(app)* the file picker's unreadable-folder test expects the OS's own message, not Unix's
- test on linux and windows on the github mirror
- comments in plain words, with the usual technical terms
- re-wrap doc paragraphs that edits had left with lines past the margin
- the Ctrl-C and hangup guards say whether they're held with a bool, not a made-up handler value
- format::local_clock asks term for the UTC offset, rather than a second copy of the localtime_r binding
- Step::run and RunError::output say the output comes back cleaned up, not exactly as printed
- CONTRIBUTING says how names change before 2.0, and lists what's waiting for it
- the README names Frame::animate_fps
- *(cli)* tinsel docs' API reference leaves out what's deprecated, showing only the names to use
- *(app)* Key and the apps guide match a shortcut on which key and what was held with it
- *(term)* cbreak and raw mode change termios directly on macOS and most of Linux rather than starting stty, 42KB smaller and no process each time
- *(style)* an accent's hue is read without the float parser, which took 16KB of every program
- *(format)* count and bytes tell a number under 10 by its digits, not by parsing it back as a float
- the README and crate docs list the features, and how to build with less
- *(bench)* weight.sh also builds tinsel with only the feature each other crate stands for
- kind_of_number lives in format, so the command line can name a number without prompt
- Date and the month it's shown in live in a date module of their own, still tinsel::prompt's, so the calendar needn't ask prompt for them
- Key, NamedKey and Mods live in a keys module of their own, still tinsel::app's, so prompts can be scripted without apps
- the program's name comes from term, so the panic hook needn't ask history for it
- one_row lives in text, so spinners and progress bars no longer reach into live for it
- *(bench)* ratatui draws the dashboard in tinsel's colours, with its scrollbar, rule and highlight, so both send the same screen
- *(app)* a screen drawn from nothing is sent a style at a time when that's shorter, so the bench's first frame is 6.4KB, down from 9.9KB
- *(app)* a screen drawn from nothing is cleared first and its blanks stepped over, not erased, sending 5% less
- *(app)* the top left corner is reached with ESC [H, three bytes fewer than ESC [1;1H
- *(bench)* weight.sh counts the dependencies a crate brings, not itself among them, so tinsel shows 0
- *(bench)* weight.sh compares the packages, build time and binary size of tinsel against ratatui, cursive, clap, indicatif, inquire, dialoguer and comfy-table
- tinsel docs has a guide for coming from ratatui, indicatif, inquire, dialoguer, clap and comfy-table
- *(app)* a frame moves on to the next row with a line break rather than a place on the screen, sending 5% less
- the README, crate docs and apps guide list Focus, Checkbox, Radio, Dropdown, the menus and Palette
- the CLI guide, README and crate docs show tab completion
- the apps guide and README show widgets of your own drawn with a Pen
- the README says apps tell Ctrl-I from Tab where the terminal speaks the kitty keyboard protocol
- *(bench)* time tinsel against cursive's screens, comfy-table's and tabled's tables, and indicatif's progress bars
- *(table)* cells on one line are kept as they come, and each line is painted and padded in place
- a Block is written a line at a time, without joining its lines into a copy first
- *(app)* a change of style is only measured against a reset when something is turned off
- *(style)* numbers under 256, as colours and codes are, are written without a buffer
- *(app)* Grid draws its rows straight into cells, leaving the table's layout to cells with newlines or tabs
- *(app)* Panel, List, Tabs and Scrollbar draw straight into cells with a Pen, without escape codes to read back
- *(text)* char_width asks whether ambiguous characters are wide before searching the table for one
- *(style)* color_mode answers a chosen mode before asking which stream is in use, and digits skip a UTF-8 check
- *(text)* width counts ASCII a byte at a time and leaves clusters to the rest
- paint, paint_on, paint_bg, bold and Line::push build their escapes in place instead of with format!
- *(app)* frames send only the part of a style that changes, skip restyling spaces, and erase runs of blanks
- *(app)* Frame::write reads escapes as bytes without allocating, and ASCII without a width lookup
- the README and crate docs say an app can run below the prompt
- the README, crate docs and prompt docs list toggle, slider, rank, intro and outro
- the README and crate docs list Split
- the README and crate docs list FilePicker
- the README and crate docs list Calendar
- the README and crate docs list Pages
- the README and crate docs list Stopwatch and Timer
- the README and crate docs list Canvas
- the README and crate docs list TreeView
- the README and crate docs count 29 spinners and say how to make your own
- *(bench)* time tinsel's frames against ratatui's, drawn and diffed alike
- *(app)* with --cfg tinsel_bench, a frame says what it would send a terminal, for benchmarks

## [1.3.0](https://github.com/borhara/tinsel/compare/v1.2.1...v1.3.0) - 2026-11-26

### Added

- *(web)* a page's app is drawn at its element's new size straight away, not a frame later
- *(web)* a page's app follows its element's size, and run() gives back stop() to end it
- *(cli)* tinsel docs has an API Reference tab, every public item written from the code
- *(web)* web_app! runs any full-screen app on a web page, drawn by tinsel::web::SCRIPT
- *(web)* q on the docs' web page tells the page to leave
- *(web)* the docs on a touch screen leave out the keys' hints
- *(web)* the docs on a web page say they were built with tinsel, by its version
- *(web)* a web feature builds tinsel docs for wasm, for a web page to run

### Fixed

- *(web)* building without the web feature doesn't warn that resizing a page goes unused
- *(web)* a panic in a page's app still reaches the console, and other tests' panics their output
- *(web)* app::size gives a page's new size after it changes, not the terminal's
- *(web)* building for wasm no longer warns about the terminal's file descriptor going unused
- *(cli)* tinsel docs gives its version as tinsel v1.2.1
- *(web)* a key that isn't a character is dropped, not pressed as a space
- *(web)* a narrow docs page drops its credit line before tinsel's version or the keys' hints
- *(web)* the docs give tinsel's version one way, as tinsel --version does
- *(web)* the docs on a touch screen don't offer / to search
- *(cli)* tinsel docs keeps its footer in from the edges, as its top line is
- *(web)* the docs' footer starts in lowercase

### Other

- fail while the API reference is behind the code
- the README and CONTRIBUTING say where the API reference comes from
- test the web page's side against the docs page's wasm
- *(web)* the page's side and the app's agree on exports, keys and WASI, checked with node
- *(web)* the page's side gives its WASI and its keys' numbers on their own, for testing
- *(web)* name the recording app's shared types, as clippy asks
- build the web feature and the docs page for wasm
- *(web)* the page's driver passes on resizes, ticks, the mouse, focus, Ctrl-C and panics
- *(web)* format web_app! and the web module as rustfmt does
- *(web)* the browser guide says how to put an app on your site
- *(web)* the README and CONTRIBUTING say any app can run on a web page
- *(web)* tinsel docs has a guide to running an app in a browser
- *(web)* CONTRIBUTING says how the docs are built for the web
- the README says the docs reader runs in a browser at tinsel.shiv.mov
- *(web)* say which of WASI the docs' page has to answer
- *(web)* the docs say when a frame is the same as the last, for the page to leave it be
- *(web)* the page turns on the docs' credit line, as it turns off their hints

## [1.2.1](https://github.com/borhara/tinsel/compare/v1.2.0...v1.2.1) - 2026-11-26

### Fixed

- *(cli)* tinsel docs leaves out a changelog heading with nothing under it, as Unreleased is between releases

## [1.2.0](https://github.com/borhara/tinsel/compare/v1.1.0...v1.2.0) - 2026-11-26

### Added

- *(cli)* tinsel docs reads the guides and changelog in a full-screen reader drawn by tinsel, its examples running as you read
- ASCII glyphs for terminals whose fonts lack the symbols, and TINSEL_AMBIGUOUS=wide for ones that draw ambiguous characters two columns across
- *(app)* Frame::html keeps to a terminal's grid in any font, drawing lines and blocks and holding other symbols to their cells
- *(image)* photos stand the way they were taken, and big ones decode on another thread while Image::pending says so
- *(image)* kitty shows JPEG and GIF too, decoded in tinsel behind the decode feature and shrunk to the screen
- *(app)* Frame::image shows a picture at full resolution through kitty's graphics or iTerm2's inline images, and image::support says when the terminal can't

### Fixed

- *(image)* build on rust 1.85 again, without a let-chain
- *(cli)* tinsel docs jumps to a heading where the page shows it, wrapping both at the same width
- *(term)* a terminal giving fewer pixels than cells gets the usual cell size, not pictures a pixel wide
- *(image)* leaving the screen tells kitty to drop its pictures only where kitty was sent some
- *(image)* kitty frees a picture nothing shows, rather than fill its storage till it drops ones tinsel thinks it still has
- *(image)* a JPEG or GIF put in a frame without a check decodes off the run loop, and one that won't decode isn't sent to kitty as a PNG
- *(image)* a GIF saying it's bigger than any camera makes is an error, not an abort as it asks for gigabytes

### Other

- *(glyphs)* say that an app's own quotes, dashes and arrows go as ASCII too
- *(image)* a picture is shrunk for the screen on the thread that decodes it, and kept, so sending it again costs nothing
- *(app)* frames without pictures skip asking the terminal its cell size
- *(image)* the header and the JPEG decoder walk segments the same way, so a restart marker before the frame header reads in both
- check on rustup's stable rust, as the old ci did, not nixpkgs' whose clippy runs ahead
- the release tag's message carries its part of the changelog, for forges without releases
- the readme's command-line example declares --replicas, which it reads and would panic without
- the readme's fragments are compiled from copies that have to match it, since doc tests skip them
- the release script makes a github release too, from its part of the changelog

## [1.1.0](https://github.com/borhara/tinsel/compare/v1.0.1...v1.1.0) - 2026-11-25

### Added

- *(cli)* an option's value can be named bare in its spec, as in -o FILE
- *(prompt)* Form asks several questions as one, going back and forth between them, and looks the answers over to change any before going on
- *(cli)* Cli reads flags, options, arguments and subcommands from one description, which draws --help too, and says what was probably meant when a flag or command is mistyped

### Fixed

- *(cli)* a mistyped program flag in a subcommand gets a did-you-mean hint too
- *(cli)* a run of short flags in a subcommand gives the program's options their value, as in -rus-east-1

### Other

- the release script sees the feat and fix commits since the last tag, which pipefail hid when grep stopped at the first
- build and lint the windows and macos code too, since nothing runs it
- check the msrv builds instead of testing it again, and drop the coverage run
- *(processes)* the pseudo-terminal tests name their terminal, so a runner's TERM=dumb doesn't reach them
- cut releases from your machine with scripts/release.sh
- run the checks on tangled's spindle instead of github actions
- *(cli)* an option whose value is named bare in its spec, as in -o FILE, still takes one
- show Form in the readme and the crate docs
- *(examples)* ask a few questions as one in a form example
- *(prompt)* questions work out their answer without a terminal apart from asking, and a frame can keep lines above what it draws
- *(prompt)* describe how a Form should ask several questions, go back with answers kept, look them over to change any, and answer from a pipe
- show Cli in the readme and the crate docs
- *(examples)* read the command line in a cli example, with subcommands, a typed value and typos to try
- *(cli)* describe how Cli should read flags, options, arguments and subcommands, print help and versions, and say what was probably meant
- show the tvim screenshots side by side in the readme
- show tvim beside the other full-screen apps in the readme
- only feat, fix, perf and breaking commits open a release
- list every example in the readme, and add contributing and license sections

## [1.0.1](https://github.com/borhara/tinsel/compare/v1.0.0...v1.0.1) - 2026-11-18

### Fixed

- a progress bar is one unbroken line, its tip fading in rather than leaving a half-cell gap

### Other

- mention full-screen apps in crate metadata

## [1.0.0](https://github.com/borhara/tinsel/compare/v0.5.0...v1.0.0) - 2026-11-17

tinsel is stable: from here on, breaking changes wait for 2.0. Enums that may grow are
`#[non_exhaustive]`, so new variants arrive in minor releases.

### Breaking

- `prompt::Date`'s fields are private: build one with `Date::new`, which checks it's a real date, and read it with `year()`, `month()` and `day()`
- `style::RAMP` is a slice, `&[Rgb]`, rather than an array of three
- Ctrl-C while tinsel draws ends the program by the signal itself, so shell loops stop too, rather than exiting with status 130 (Windows still exits with 130)
- a Ctrl-C handler the program set up itself, or an ignored Ctrl-C, is left in place on Unix rather than replaced
- `prompt::password` and other secret questions are never read from a pipe; without a terminal they return `NotATerminal`
- `TINSEL_NO_FOCUS` and `TINSEL_NO_HISTORY` set but empty leave things on, as an empty `NO_COLOR` does


### Added

- *(app)* Keymap::Picker moves through a list with Ctrl-N, Ctrl-P and Tab, leaving the letters for the box above it
- *(app)* TextInput says what each key did with Edit, keeps a History, takes its own idea of a word, and its cursor can be read, moved, typed at and shown as the terminal's
- *(app)* keep_in_view scrolls a list as little as it can to show what's selected
- *(text)* fuzzy matches typed letters against names and paths with a score and the places they hit, and highlight draws those places their own way
- *(app)* Scrollbar is a widget of its own, in any colour, with or without its track
- *(app)* hline and vline draw rules that join up with the lines they meet
- *(app)* print_right and print_center line text up in a row, fade_outside fades all but one rectangle, and a Rect splits off its edges
- *(app)* a Modal can be placed, filled and left undimmed, fades what's behind in as it opens, and Frame::modal gives back where its inside goes, beside a public Frame::shadow
- *(app)* Panel::background fills a panel with a colour of its own, for popups over text
- *(app)* Job runs work on a thread of its own, wakes the app when it's done and hands the result over when polled
- *(clipboard)* copy and paste with the system's own tools, asking the terminal with OSC 52 where there are none and over ssh
- *(format)* grouped marks off thousands, ago_long says how long ago in words, and local_clock gives the time of day in the local zone
- *(text)* truncate_start keeps a path's end, and char_width_at and width_with_tabs measure tabs to the next stop
- *(app)* keys read and write vim's notation, <C-a> and <Esc>, with Key::parse_sequence for several, and Key::symbol shows them as ⌃A
- *(app)* Frame::ambient_at sets the ambient clock on its own, for testing ambient animation apart from motion
- *(app)* [**breaking**] an app is told its size with a Resize before its first frame, and app::size gives the screen's size at any time
- *(app)* set_background colours the window margin too, and the window's colour is sent again once the app settles and whenever focus comes back
- *(anim)* Glide eases a value from one place to another, and Glider glides to wherever it's told, asking for frames until it lands
- *(app)* [**breaking**] apps are drawn only when something happens or a frame asks, with animate, animate_at and redraw_at, and ambient animation rests while the terminal is in the background
- every public type can be printed with {:?}, small ones hash and compare, and builders and displays warn when dropped unused
- *(style)* [**breaking**] ColorMode::Ansi16 draws in the 16 basic colours where TERM promises no more, keeping pinks magenta, and doctor says so
- *(live)* [**breaking**] a step's command can be handed over or lent, chooses what it reads with stdin, and RunError says the program, exit code and what went wrong
- *(app)* [**breaking**] time is f64 seconds, so animations stay smooth however long an app runs, and toasts are told when they were pushed like modals are
- [**breaking**] with_theme, with_accent, with_output and with_target scope a setting to one closure like with_color_mode, and every TINSEL_ variable ignores case and spaces
- *(app)* [**breaking**] keys carry their modifiers, so alt-b and ctrl-left arrive as themselves, and the mouse reports drags, releases and the middle button
- [**breaking**] enums that may grow are non_exhaustive, and JsonError says where and what through methods
- *(app)* Event::Focus says when the terminal window gains or loses focus
- *(app)* app::redraw sends the whole screen again with the next frame
- *(app)* Frame::set_window_color colours the terminal's own background, padding included
- *(app)* Frame::bare lets the terminal's own background show behind part of the screen
- *(app)* Frame::dim_by dims part of the screen by a chosen amount
- markdown_in draws markdown wrapped to a given width, for a pane beside something else
- *(app)* App::fps is asked after every frame, so an app can speed up while something moves
- *(sparkles)* wandering stars fade out and light up again somewhere else
- *(app)* App::ctrl_c_quits lets an app take Ctrl-C as an ordinary key
- *(app)* Frame::set_background paints the frame in its own colour, kept through clear and dim
- *(app)* Frame::set_cursor_color colours the terminal's cursor
- *(app)* a frame can show the terminal's own cursor, as a block, bar or underline
- *(app)* Frame::print_from is public, for text scrolled sideways
- *(highlight)* Lang::highlight colours one line of source

### Fixed

- *(live)* a step's command can be set up on one thread and run on another again, as StepCommand is Send and Sync
- TINSEL_NO_FOCUS and TINSEL_NO_HISTORY set but empty leave things on, as an empty NO_COLOR does, and doctor says so
- *(app)* Grid::loading(false) takes back an earlier loading(true), and function keys are documented up to F24 as they're read
- *(clipboard)* paste gives up on a tool that hangs, and Windows copies and pastes in UTF-8
- *(app)* one app runs at a time, other threads' panics wait until the screen is left, piped apps get their first Resize, a failed suspend ends the loop, and redraw works from any thread
- *(live)* a question holds off the focus watch, only a panic that ends the program stops the displays, progress left short says so, line breaks count as rows, and history is never kept in the current directory
- *(prompt)* [**breaking**] a Date is always a real one, a paste never answers a question, secrets stay secret, the editor runs as git runs it in a file only you can read, and a killed question puts the terminal back
- *(text)* links can't carry escapes out of themselves, markdown tables and long unclosed marks are safe, code carets line up after tabs, kv keys line up by columns, and charts take infinities and bad maximums
- *(term)* Ctrl-C ends by the signal itself and leaves a program's own handler alone, and displays that overlap put the terminal back only when the last one ends
- *(live)* [**breaking**] a live display and a progress line start drawing at their first step or update, so every builder setting holds from the first frame
- *(prompt)* a question counts the rows its lines wrap onto and draws only what fits, so a long answer leaves nothing behind
- *(prompt)* Alt and Ctrl with an arrow move by words instead of cancelling or eating keys, and a paste is typed in whole
- exiting mid-run with std::process::exit puts the terminal back, and keys typed meanwhile are said to be lost where Linux won't take them back
- *(term)* the background colour is asked on the stream tinsel draws on, so TINSEL_TARGET=stderr gets its theme
- *(prompt)* with stderr sent elsewhere a question is NotATerminal rather than waiting unseen
- *(region)* a view that panicked isn't called again on the way out, and the cursor always comes back
- questions and editors hold every display still, and messages print above a display rather than under its next frame
- *(live)* step times read as format::duration says them, 300ms rather than 0.3s, like a spinner's
- *(live)* a line break in a label, detail or progress text no longer makes the display creep down
- TERM=dumb gets plain lines rather than displays redrawn in place
- *(prompt)* typing ~ into a path no longer panics, and completes to the home folder
- *(output)* a capture inside a capture gets its own output instead of waiting forever
- *(term)* a background colour reply with too many digits a channel is ignored instead of overflowing
- *(history)* times in the cache that can't be durations are left out, instead of panicking later
- *(app)* a hangup or kill puts the terminal back before the app ends, unless the program handles it itself
- *(app)* each frame reuses the cells of the one before last, and escape codes are written straight into the output
- *(app)* a resized window is redrawn within a tenth of a second, however slowly the app ticks
- *(app)* an input scrolls back from its cursor, so a long value draws quickly and a wide letter under the caret stays in view
- *(app)* a grid lays out only the rows that show, so a long table draws as fast as a short one
- *(app)* accents written as separate characters stay on their letter instead of vanishing
- *(app)* a rectangle reaching past usize::MAX is cut down instead of overflowing
- *(app)* the panic hook is put back after an app, even one that panicked, and a hook set meanwhile is kept
- *(app)* an app ends with an error when its terminal goes away, instead of spinning with no keyboard
- *(app)* a wake as the app starts is never lost, so later wakes keep arriving
- *(app)* a paste that never ends is handed over once it goes quiet, so keys and ctrl-c work again
- *(app)* a big paste is read in one pass, not searched again after every byte
- *(app)* an escape sequence cut short by another is read as Esc, not a stray letter
- *(app)* ctrl-s, ctrl-q, ctrl-v and ctrl-o reach the app instead of the terminal
- *(cli)* flags work before the command, --version says which tinsel this is, unknown flags, stray words and a bad --bar are usage errors, and JSON from doctor and timings comes without blank lines
- *(panic)* the panic hook passes a panic on to any hook set before it, and installing it twice does nothing
- *(layout)* diff finds its edits by Myers' algorithm split at the middle, so long texts take memory in proportion to their length rather than its square
- *(layout)* a caret is as wide as the characters it underlines, so ^^^^ sits under all of 名前
- *(chart)* values that aren't finite are left out of a chart's range and its histogram bins, and a waveform of NaN has played nothing
- *(format)* sizes, counts and times are rounded before their unit is picked, so 999,999 reads 1.0M rather than 1000k
- *(table)* a tab is measured as the one column frames draw it as, and a cell's tabs reach the next stop and its newlines start new lines
- *(markdown)* numbered lists count per level from their first number, items keep their continuation lines, a lone * is a star, and narrow widths are kept to
- *(text)* widths come from Unicode 17 and count emoji sequences, flags and marks as one; wrap and truncate go by columns and keep escapes
- *(style)* 256-colour terminals get the nearest palette colour, from xterm's real cube levels or its grey ramp
- *(style)* only one thread ever asks the terminal for its background, and a theme set in code always wins
- *(style)* colour is decided for stdout and stderr apart, follows FORCE_COLOR, CLICOLOR_FORCE, CLICOLOR and TERM=dumb, and a mode set in code always wins
- *(doctor)* an environment variable that isn't UTF-8 is read lossily instead of stopping doctor
- *(highlight)* a long line is coloured in linear time instead of copying the rest of it at every token
- *(json)* deep nesting is an error instead of a stack overflow, and strings can't carry control characters to the terminal
- *(toasts)* a toast is drawn as its rounded outline over what's behind, with no square fill around it
- *(toasts)* the countdown along a toast's bottom edge fades its last cell, so it shrinks smoothly
- *(app)* colour changes go out before the frame they belong to, so the terminal repaints its padding with them

### Other

- *(app)* match the panic's place with file!(), which Windows spells with backslashes
- *(live)* remember_as takes any string, owned or borrowed, as the other names kept do
- *(style)* [**breaking**] RAMP is a slice, so its stops can change without breaking code that uses it
- *(app)* a changed row sends only the cells that changed, with runs close together sent as one
- the README says what stays stable and what each platform needs, and its examples run as doc tests
- every function that can fail says how, under Errors
- *(highlight)* [**breaking**] IntoLang is sealed, and takes a String as well as a &str or a Lang
- *(app)* [**breaking**] Event::Resize names its width and height, Frame::cursor gives a TerminalCursor and TextArea::cursor a Position, so no tuple has to be remembered
- [**breaking**] gradient, sample, RAMP and blink live in style alone, as the crate root was meant to leave them
- [**breaking**] the crate root keeps what most programs use, with gradients and the like in style, animation pieces in anim and IntoLang in highlight
- [**breaking**] colours come before the text they colour everywhere, as in paint, and paint_on and paint_bg colour text on a background or the background alone
- *(prompt)* [**breaking**] lists start on what selected() says, suggestions take any strings like options do, and each list says what its answer is
- [**breaking**] builders choose a spinner and bar with spinner() and bar(), like their other options, and an iterator's progress line is as_progress()
- [**breaking**] markdown at a chosen width is markdown::wrapped, the terminal's width is terminal_width and the width text wraps to is text::content_width
- *(app)* [**breaking**] widgets take events with handle, and navigate, Scroll and GridState say whether vim's letters move them with a Keymap
- *(app)* [**breaking**] Frame::fade and fade_by mix towards the background and Frame::transparent shows the terminal's own, so neither is mistaken for faint text
- *(app)* [**breaking**] a grid's cursor row and scroll are app::GridState, handed over with Grid::state, so it isn't mistaken for the terminal's cursor
- *(app)* [**breaking**] the one-line text box is app::TextInput, so it isn't mistaken for prompt::Input
- *(term)* run the keyboard check all ten times in a plain loop
- *(live)* split into modules for commands, drawing, the timeline and tests
- *(prompt)* split into modules for the shared parts, text, lists, dates, the editor, scripts and tests
- *(processes)* a child left running by a failed test is killed, and finishing waits a minute at most
- *(live)* expect step times under a second in milliseconds, as they're now shown
- live displays, regions and spinners share one Mode and one lock helper
- *(spin)* check what spin hands back instead of comparing unit values
- *(app)* lists and scrolling views move by one table of keys
- *(app)* an input and a text area share one set of line-editing keys
- *(chart)* charts draw with the widgets' block levels instead of a copy of their own
- *(style)* Line::wrap reads its text with the shared tokenizer, so a character and its marks stay together
- leave the formatting config and contributing guide out of the package, and build docs.rs once
- link the screenshots in full, so they show on crates.io too

## [0.5.0](https://github.com/borhara/tinsel/compare/v0.4.1...v0.5.0) - 2026-11-16

### Added

- *(card)* printed cards fit what is inside by default, with fill for the full width

### Fixed

- *(card)* a wrapped row keeps two clear columns on the right, as on the left, instead of running into the border
- a question asked under a live display holds it still, so the display stops drawing over it and stops reading the keys typed into it

## [0.4.1](https://github.com/borhara/tinsel/compare/v0.4.0...v0.4.1) - 2026-11-16

### Fixed

- a card row too wide for its box wraps inside it, under its value, instead of pushing the right border out

## [0.4.0](https://github.com/borhara/tinsel/compare/v0.3.1...v0.4.0) - 2026-11-14

### Added

- debug builds stop at a table or grid row with more cells than headers
- doctor says what tinsel decided about the terminal and why, and flags settings it can't use
- capture what your own code prints, and with_color_mode for one closure on one thread
- Ctrl-C, focus and background detection on Windows, as on Unix
- *(app)* Loading, a spinner with a shimmering label and a live bar once there's progress
- *(app)* TextArea, a box for several lines that wraps, scrolls and keeps pasted line breaks
- *(app)* ScrollView and Scroll, for logs and long text, following the end as it grows
- *(app)* [**breaking**] pastes arrive whole as Event::Paste, so a pasted newline isn't Enter

### Fixed

- NaN reads as missing in charts and as no progress in bars, never as NaN%

### Other

- CI runs the tests on every platform, not just the build
- run the piped, settings, panic and Ctrl-C scenarios on Windows too

## [0.3.1](https://github.com/borhara/tinsel/compare/v0.3.0...v0.3.1) - 2026-11-13

### Fixed

- *(app)* let a grid fill a column that has no header
- *(highlight)* treat the word after a spaced pipe as a command
- *(highlight)* colour shell flags like --release as flags
- *(card)* keep a space after a key of ten or more characters

### Other

- *(history)* keep the scratch history off disk, so Windows doesn't save it to /nonexistent
- set TERM for the terminal test, so less draws on CI
- *(app)* pin the accent in the web page tests
- *(app)* pin the accent in the colour tests
- check help width with stdout piped, so COLUMNS decides
- run terminal, pipe and process-wide tests in child processes
- *(prompt)* cover errors, keys, dates, the editor and every list
- *(prompt)* make path completion, the editor and key reading testable
- *(app)* run, drive, read keys and suspend through non-generic cores
- *(live)* cover every mode, commands, estimates and panics
- *(live)* keep step decisions out of generic functions
- *(help)* cover loose items, footers, faded examples and animation
- *(help)* animate through the output stream
- *(spin)* cover spinners, progress lines and iterators
- *(spin)* keep try_spin's decisions out of the generic function
- *(region)* cover drawing, logging and panics mid-draw
- *(region)* join the drawing thread without an impossible branch
- *(app)* cover wrapping escapes, sizes, panels and lists
- *(app)* cover grid alignment, headings, stripes and loading
- *(app)* draw a grid's header and rows without impossible branches
- *(app)* split lengths outside the generic function
- *(widgets)* cover waveform bars, card titles and fitted cards
- *(widgets)* style labels through a reference
- *(markdown)* cover headings, rules, task lists and inline markup
- *(markdown)* drop two checks that were always true
- *(block)* cover printing, events and paging
- *(block)* page through a pager passed in
- *(panic)* build the report without branches that never run
- *(notify)* cover every kind of notification
- *(notify)* choose and send notifications from values passed in
- *(message)* cover every message, counter, title and report
- *(table)* cover sorting, units, titles, stripes and footers
- *(highlight)* cover language names, sections and shell variables
- *(layout)* cover links, columns and code excerpts
- *(app)* cover codes frames drop and dimming in either theme
- *(app)* cover deleting forwards and the caret in colour
- *(app)* cover narrow modals and every toast mark
- *(app)* cover four-byte characters
- *(tree)* cover printing and formatting
- *(chart)* cover bars, meters, histograms and heatmaps
- *(json)* cover empty objects, long arrays and every mistake
- *(format)* cover every size of number and age
- *(text)* cover every escape and long words starting a line
- *(history)* cover saving, reporting and unwritable folders
- *(history)* load and report timings from any folder
- *(watch)* cover focus reports, typing and coming back
- *(watch)* read focus reports from any reader, at any time
- *(term)* cover stty failures, saved settings and size fallbacks
- *(term)* share the size fallback and hand keys back to any terminal
- *(fps)* cover the frame rate from the environment
- *(fps)* parse TINSEL_FPS in a function of its own
- *(style)* cover colour depth, themes, accents and 256 colours
- *(style)* decide colour depth and theme from values passed in
- *(output)* cover output shapes, JSON values and capturing
- *(output)* let unit tests pretend a terminal and catch what's written
- keep the highlighter's colour test from turning colour on for the tests beside it
- rewrap the tour's help flags after the shorter tagline
- describe tinsel without pink or zero-deps in the tagline

## [0.3.0](https://github.com/borhara/tinsel/compare/v0.2.0...v0.3.0) - 2026-11-13

### Added

- *(app)* tabs with colours and badges of their own
- *(app)* a status on a panel's top border, and titles that keep their own colours
- *(app)* Frame::html and Block::html draw what the terminal shows as a web page
- *(prompt)* Confirm::lenient takes any piped answer starting with y as yes
- *(app)* group a Grid's rows under headings the cursor steps over
- *(table)* blank_cells leaves empty cells blank instead of dotted, on Table and Grid
- *(help)* use the terminal's full width for commands, options and examples
- 60fps by default, with set_fps, TINSEL_FPS and per-display rates
- *(app)* a grid column that fills the spare width
- *(app)* set the window title while an app runs
- *(card)* set a title and footer into the border, colour it and fit it to its rows

### Fixed

- *(app)* faded text in the default colour fades for real and is never bold
- *(app)* a narrow footer drops whole hints from the end and keeps its status
- *(app)* a modal's shadow fades what's under it instead of blacking it out
- *(region)* keep its frame rate between 1 and 240, like everything else
- *(app)* keep a tint under text drawn over it

### Other

- changelog entries come from commit messages, and rewrap a long line
- README pictures of the dashboard and services examples, drawn with tinsel
- *(examples)* show panel statuses, tab badges, grouped grid rows and window titles

## [0.2.0](https://github.com/borhara/tinsel/compare/v0.1.0...v0.2.0) - 2026-11-13

### Added

- keys with a timeout, Ctrl-C choices, pre-filled input and the right arrow to answer
- *(prompt)* answer questions from a script of keys, for tests
- *(app)* counts on panel titles and a footer with a status
- *(app)* toasts that slide into a corner
- *(app)* suspend to run something in the normal terminal
- *(app)* wake a running app from other threads
- *(app)* modals over a faded screen
- *(app)* add modal overlays
- *(app)* a box to type into
- *(app)* a table with a cursor
- *(app)* add a grid with a cursor row and scrolling
- *(prompt)* bold the option under the cursor and summarise several answers by name
- *(demo)* ask the new list questions as steps that go back
- *(prompt)* add Select, MultiSelect and Dropdown builders
- *(prompt)* go back a question with the left arrow in confirm and input
- *(prompt)* read a piped answer in confirm
- *(live)* show time left beside step progress
- *(showcase)* show skipped, cancelled and waiting steps, a region, and --stderr
- *(region)* export Region and add tests
- *(region)* add Region for redrawing any block in place
- *(live)* turn focus and history off from code with no_focus, set_focus and set_history
- *(live)* skipped, cancelled and waiting steps, and steps that run again
- *(output)* draw on stderr with set_target

### Fixed

- *(app)* scroll grids to whole columns and mark what's off to either side
- *(spin)* line finished spinners up with Live steps

### Other

- release from main with release-plz
- split the changelog at 0.1.0
- use generic names in the demos, examples and tests
- *(app)* draw every piece together in plain text
- *(app)* add a services dashboard example
- *(app)* cover the grid
- document the list builders
- *(prompt)* read keys through a source tests can script
- document Region
- document the new step states
- *(live)* cover skipped, cancelled, waiting and repeated steps

## [0.1.0] - 2026-11-12

First release.

- `app`: full-screen terminal apps. An `App` trait (`view`, `event`, `fps`, `mouse`) run by
  `app::run`, with keys, mouse, ticks and resizes as `Event`s, only changed rows redrawn, and
  the screen given back on quit or panic; `Rect` layout (`rows`, `columns`, gaps, `center`);
  `Panel` (shimmering when focused), `List`, `Tabs`, `Plot`, `Stat`, `big`, `hints`,
  `Sparkles`, and every `Block`-drawing type as a `Widget`; `navigate`; `app::snapshot` for
  tests; `examples/dashboard.rs`
- `Live` steps that learn their usual duration and show an estimate next run
- Focus awareness: calmer animation while you're away, a notification when a long run finishes
  unnoticed, a twinkle for what finished when you return; `tinsel::notify`
- Light/dark background detection (`Theme`, `set_theme`) with the palette redrawn for light terminals
- `Live` step lists with seven spinners (`sparkle` by default), a twinkle when a step finishes,
  progress bars with a running glint, and a closing `Card`
- `spin` / `try_spin` and a standalone `Progress` bar
- Messages (`success`, `info`, `warn`, `error`, `hint`, `counter`, `title`, `rule`), `callout`
  blocks and `Report`s with cause chains (`Report::from_error`)
- `Table`, `Tree`, `pairs`, `columns`, `sparkline`, `bars`, `meter`, `diff`, `Code`, `badge`, `link`
- `prompt::{confirm, input, password, select, multiselect}` with a typed `prompt::Error`
- `Block` as the one return type for multi-line output, with `.plain()` for tests
- `set_color_mode` to force a colour mode; `NO_COLOR` and non-terminal output respected
- `text` and `format` helpers
- `Live` sub-steps (`Step::step`), folded away once they all pass; steps can run in parallel
  from any thread; `Live::log` / `Step::log` print above the display
- `Live::headless`, `advance` and `snapshot` for testing exactly what a run looks like
- `install_panic_hook`: panics as a `Report`, with a mid-draw `Live` left tidy
- `set_output` with `Output::Json` (JSON lines for every message, step, report and block) and
  `Output::Quiet`; `TINSEL_OUTPUT`
- `set_accent` / `Accent` and `TINSEL_ACCENT`, to redraw the pinks in another hue
- `Table`: `sort_by` / `sort_by_desc` (by value, understanding units), `border`, `wrap`,
  `max_width`, `footer`, `highlight`
- `Progress::unknown`, `set_total`, `add_total`; finishes on drop; `ProgressIterator`
- `Code::around`, `path`, `caret`; `Report::code`
- `histogram` and `heatmap`
- `waveform` / `live_waveform` progress bars, and `BarStyle` to use them in `Live`
  (`with_bar`) and `Progress` (`with_bar`, also on `.progress()` iterators)
- `prompt::Input` (validation, placeholders, line editing), `number`, `date` (`prompt::Date`),
  `editor`; type-to-filter in long `select` / `multiselect` lists; `prompt::Error::Invalid`
- Prompts on Windows, through the console API
- `timings`, and `tinsel timings` in the CLI, to show learned step durations
- `Step::run` and `Step::command` (`StepCommand`: `timeout`, `retries`, `tail`) run commands
  as steps; `RunError`; `Step::try_run` and `Step::retry` for closures
- `Live::timeline` and `finish_with_timeline`
- `Live` displays taller than the terminal keep working, leaving their top in scrollback
- Step notes can span several lines
- Syntax colouring in `Code` (`Code::lang`, `Lang`, picked from `Code::path` too) and
  `Code::numbers(false)`
- `Help`, with `animate` for an entrance on a terminal; `tinsel help` uses it
- `markdown`, `json` (`JsonError`) and `Block::page`
- `prompt::Input::suggestions`, `complete` and `paths` (Tab completes, → takes the
  suggestion); `prompt::confirm_typing`
