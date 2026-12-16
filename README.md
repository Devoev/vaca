# vaca

Vacation planner written in Rust.

`vaca` reads your vacation events from an `.ics` calendar (a URL, optionally
password protected, or a local file), prints a colored year calendar in the
terminal, and tells you how many vacation days you have left.

- **Green**: vacation days
- **Blue**: weekends
- **Yellow**: public holidays (plus Christmas Eve and New Year's Eve, if configured)

Only vacation on workdays counts against your allowance. Weekends and holidays
inside a vacation are free, and half holidays cost half a day.

## Installation

Requires Rust 1.88 or newer.

```sh
cargo install --path .
```

## Configuration

`vaca` reads its config from `~/.config/vaca/config.toml` (on Linux, the
platform's config directory elsewhere). Use `--config <PATH>` to read it from
somewhere else. See [`example/config.toml`](example/config.toml) for a
complete, commented example.

```toml
[calendar]
source = "https://example.com/calendars/me/vacation.ics"  # or a path to an .ics file
keyword = "Urlaub"            # events whose title contains this count as vacation
username = "me"               # optional
password = "secret"           # optional, see below

[holidays]
country = "DE"                # ISO 3166-1 alpha-2 code
christmas_eve = "half"        # "full" (default), "half" or "none"
new_years_eve = "half"

[allowance]
default = 30                  # for years not listed below
carry_over = "03-31"          # "unlimited" (default), "none" or "MM-DD"

[allowance.years]
2025 = 28

[colors]                      # optional
vacation = "green"            # color names or hex like "#ff8800"
weekend = "blue"
holiday = "yellow"
```

### Calendar source and password

Relative file paths in `source` are resolved against the config file's
directory. For URLs, `vaca` uses HTTP basic auth when a `username` is set.
The password is taken from the `VACA_PASSWORD` environment variable if it is
set, otherwise from `password` in the config file.

Multi-day all-day events count every day from the start date up to the end
date, not including the end date (the normal iCalendar convention).

### Holidays

Holidays come from the [`holidays`](https://crates.io/crates/holidays) crate,
which has national holidays (no regional ones) for 2000–2030. For other years
`vaca` prints a warning and shows only weekends.

`christmas_eve` and `new_years_eve` can be `"full"` (free day), `"half"`
(taking it off costs 0.5 days) or `"none"` (only a holiday if the country
says so).

### Allowance and carry-over

Each year in the range needs an allowance, either under `[allowance.years]` or
through `default`. Days left at the end of a year carry over to the next year
according to `carry_over`:

- `"unlimited"`: left-over days never expire.
- `"none"`: left-over days are lost at the end of the year.
- `"MM-DD"`, e.g. `"03-31"`: carried-over days must be used by that date of
  the next year. They are used before the new year's days, and `vaca` tells
  you how many will expire.

## Usage

```sh
vaca                         # current year's calendar and remaining days
vaca --summary               # only the remaining days
vaca --from 2026 --to 2027   # calendars for all years from 2026 to 2027
vaca --columns 3             # 3 months per row
```

| Option            | Description                                                                 |
| ----------------- | --------------------------------------------------------------------------- |
| `-c, --config`    | Path to the config file                                                     |
| `--from <YEAR>`   | First year to show (default: the current year, or `--to` if earlier)        |
| `--to <YEAR>`     | Last year to show (default: the current year, or `--from` if later)         |
| `--columns <N>`   | Months per row, 1–12 (default: 4)                                           |
| `-s, --summary`   | Only print the remaining days, without calendars                            |

Without `--from` or `--to`, only the current year's calendar is printed. If you
pass `--from` and/or `--to`, the calendars for every year in the range are
printed.

`--from` and `--to` only choose which calendars are shown. The remaining days
are always computed from the earliest year in `allowance.years` (or the current
year) to the later of the latest year in `allowance.years` and the current year,
starting with nothing carried over. To start the balance at a different year,
change the years listed in `allowance.years`.

To try it out without your own calendar:

```sh
cargo run -- --config example/config.toml
```

## Project layout

- `src/main.rs`: entry point, connects config, calendar and output
- `src/cli.rs`: command line arguments (clap)
- `src/config.rs`: config file format and loading (serde + toml)
- `src/source.rs`: downloading or reading the `.ics` file and extracting vacation dates
- `src/cal_date.rs`: `CalendarDate`, a date classified as workday, weekend, holiday or half holiday
- `src/holiday.rs`: holiday rules that decide how a date is classified
- `src/planner.rs`: `Planner`, which computes the yearly balances and carry-over
- `src/display.rs`: draws the colored month and year calendars
