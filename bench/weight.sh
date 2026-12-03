#!/usr/bin/env bash
# How heavy each crate is to depend on: the packages it brings with it, how long a
# clean release build of a small program takes, and how big that program is. Each program
# is built in a folder of its own under a temporary directory, from nothing, with the newest
# release. tinsel's does what "all five" does between them: a screen of an app, a command
# line, a progress bar, a question and a table. The rows after it turn on only the feature
# each of the others stands for, with none at all for a progress bar or a table.
#
#   bench/weight.sh            every crate
#   bench/weight.sh tinsel     one
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/tinsel-weight.XXXXXX")
trap 'rm -rf "$work"' EXIT

# name, what to add, and a main that uses it
crates=(
  "tinsel|tinsel --path $here|let mut f = tinsel::app::Frame::new(10, 1); f.render(f.area(), \"hi\"); println!(\"{}\", f.snapshot()); let _ = tinsel::Cli::new(\"x\", \"\").parse(); tinsel::Progress::new(\"\", 1).finish(); let _ = tinsel::prompt::input(\"name?\", None); tinsel::Table::new([\"a\"]).print();"
  "tinsel app|tinsel --path $here --no-default-features --features app|let mut f = tinsel::app::Frame::new(10, 1); f.render(f.area(), \"hi\"); println!(\"{}\", f.snapshot());"
  "tinsel cli|tinsel --path $here --no-default-features --features cli|let _ = tinsel::Cli::new(\"x\", \"\").parse();"
  "tinsel bar|tinsel --path $here --no-default-features|let p = tinsel::Progress::new(\"\", 10); p.inc(1); p.finish();"
  "tinsel ask|tinsel --path $here --no-default-features --features prompt|let _ = tinsel::prompt::input(\"name?\", None);"
  "tinsel table|tinsel --path $here --no-default-features|tinsel::Table::new([\"a\", \"b\"]).row([\"1\", \"2\"]).print();"
  "ratatui|ratatui|let mut t = ratatui::init(); t.draw(|f| f.render_widget(ratatui::widgets::Paragraph::new(\"hi\"), f.area())).unwrap(); ratatui::restore();"
  "cursive|cursive|let mut s = cursive::default(); s.add_layer(cursive::views::TextView::new(\"hi\")); s.run();"
  "clap|clap|let m = clap::Command::new(\"x\").arg(clap::Arg::new(\"a\")).get_matches(); println!(\"{:?}\", m.get_one::<String>(\"a\"));"
  "indicatif|indicatif|let p = indicatif::ProgressBar::new(10); p.inc(1); p.finish();"
  "inquire|inquire|let _ = inquire::Text::new(\"name?\").prompt();"
  "dialoguer|dialoguer|let _ = dialoguer::Input::<String>::new().with_prompt(\"name?\").interact_text();"
  "comfy-table|comfy-table|let mut t = comfy_table::Table::new(); t.add_row([\"a\", \"b\"]); println!(\"{t}\");"
  "all five|ratatui clap indicatif inquire comfy-table|let mut t = ratatui::init(); t.draw(|f| f.render_widget(ratatui::widgets::Paragraph::new(\"hi\"), f.area())).unwrap(); ratatui::restore(); let _ = clap::Command::new(\"x\").get_matches(); indicatif::ProgressBar::new(1).finish(); let _ = inquire::Text::new(\"name?\").prompt(); println!(\"{}\", comfy_table::Table::new());"
)

now() { python3 -c 'import time; print(time.time())'; }

printf '%-12s %9s %9s %10s\n' crate deps build binary
for entry in "${crates[@]}"; do
  IFS='|' read -r name adds body <<<"$entry"
  if [[ $# -gt 0 && $name != "$1" ]]; then
    continue
  fi
  dir="$work/${name// /-}"
  cargo new -q --name weigh "$dir"
  # shellcheck disable=SC2086
  (cd "$dir" && cargo add -q $adds)
  printf 'fn main() {\n    %s\n}\n' "$body" >"$dir/src/main.rs"
  (cd "$dir" && cargo fetch -q)
  start=$(now)
  (cd "$dir" && cargo build -q --release --offline)
  took=$(echo "$(now) - $start" | bc)
  # every package built for this machine but the program and the crates it asked for
  built=$(cd "$dir" && cargo tree -q --offline -e normal,build --prefix none | sed 's/ (\*)$//' | sort -u | wc -l)
  asked=$(cd "$dir" && cargo tree -q --offline -e normal --depth 1 --prefix none | tail -n +2 | wc -l)
  deps=$((built - 1 - asked))
  bytes=$(wc -c <"$dir/target/release/weigh")
  printf '%-12s %9d %8.1fs %8dKB\n' "$name" "$deps" "$took" $((bytes / 1024))
done
