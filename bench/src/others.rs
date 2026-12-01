//! What isn't a full screen: tables printed once, and progress bars counted up in a loop.

use std::hint::black_box;
use std::sync::Arc;

use super::time;

const TABLE_ROWS: usize = 200;

fn record(i: usize) -> [String; 6] {
    [
        format!("svc-{i:03}"),
        ["running", "queued", "failed", "done"][i % 4].to_string(),
        format!("{}", i * 37 % 1000),
        format!("{}.{}s", i * 7 % 60, i % 10),
        format!("eu-west-{}", i % 3 + 1),
        format!("worker-{}", i % 8),
    ]
}

const HEADERS: [&str; 6] = ["name", "state", "requests", "took", "region", "worker"];

/// A table of 6 columns by [`TABLE_ROWS`], built and turned into a string.
pub fn tables(only: Option<&str>) {
    let records: Vec<[String; 6]> = (0..TABLE_ROWS).map(record).collect();
    type Maker<'a> = (&'static str, Box<dyn Fn() -> String + 'a>);
    let makers: Vec<Maker> = vec![
        (
            "tinsel",
            Box::new(|| {
                tinsel::with_color_mode(tinsel::ColorMode::None, || {
                    let t = records
                        .iter()
                        .fold(tinsel::Table::new(HEADERS), |t, r| t.row(r.iter().map(String::as_str)));
                    t.to_string()
                })
            }),
        ),
        (
            "tinsel+colour",
            Box::new(|| {
                tinsel::with_color_mode(tinsel::ColorMode::TrueColor, || {
                    let t = records
                        .iter()
                        .fold(tinsel::Table::new(HEADERS), |t, r| t.row(r.iter().map(String::as_str)));
                    t.to_string()
                })
            }),
        ),
        (
            "comfy-table",
            Box::new(|| {
                let mut t = comfy_table::Table::new();
                t.set_header(HEADERS);
                for r in &records {
                    t.add_row(r);
                }
                t.to_string()
            }),
        ),
        (
            "tabled",
            Box::new(|| {
                let mut b = tabled::builder::Builder::default();
                b.push_record(HEADERS);
                for r in &records {
                    b.push_record(r);
                }
                b.build().to_string()
            }),
        ),
    ];
    println!("table, {} rows × 6 columns, built and turned into a string", TABLE_ROWS);
    let results: Vec<_> = makers
        .iter()
        .filter(|(name, _)| only.is_none_or(|o| name.starts_with(o)))
        .map(|(name, make)| {
            let (t, bytes) = time(|_| black_box(make()).len());
            (*name, t, bytes)
        })
        .collect();
    super::report(results, "bytes");
}

/// Progress bars counted up a million times, nothing drawn: the cost of the count itself.
pub fn progress(only: Option<&str>) {
    const N: u64 = 1_000_000;
    let wanted = |name: &str| only.is_none_or(|o| name.starts_with(o));
    for threads in [1, 8] {
        println!("progress bar, {N} increments over {threads} thread(s), nothing drawn");
        let mut results = Vec::new();
        if wanted("tinsel") {
            let (t, _) = time(|_| {
                // quiet, so finishing it doesn't print a line; counting is the same either way
                tinsel::with_output(tinsel::Output::Quiet, || {
                    let p = tinsel::Progress::new("count", N);
                    std::thread::scope(|s| {
                        for _ in 0..threads {
                            s.spawn(|| {
                                for _ in 0..N / threads {
                                    p.inc(1);
                                }
                            });
                        }
                    });
                    black_box(&p);
                });
                0
            });
            results.push(("tinsel", t, 0));
        }
        if wanted("indicatif") {
            let (t, _) = time(|_| {
                let p = Arc::new(indicatif::ProgressBar::with_draw_target(
                    Some(N),
                    indicatif::ProgressDrawTarget::hidden(),
                ));
                std::thread::scope(|s| {
                    for _ in 0..threads {
                        let p = p.clone();
                        s.spawn(move || {
                            for _ in 0..N / threads {
                                p.inc(1);
                            }
                        });
                    }
                });
                black_box(&p);
                0
            });
            results.push(("indicatif", t, 0));
        }
        super::report(results, "");
    }
}
