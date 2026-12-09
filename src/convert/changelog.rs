// `version` is the first release with the new value, and `before` describes
// earlier releases. Availability is `none`, `all`, or an Enigo platform list.
// For a rename, `symbol` names the current key and `before` gives its older spelling.
use std::{collections::BTreeMap, fmt, ops::Bound};

pub use semver::Version;

use super::table::Table;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Backend {
  Enigo,
  Hut,
  Windows,
  Winit,
}

impl Backend {
  fn symbol_column(self) -> usize {
    match self {
      Self::Enigo => 6,
      Self::Hut => 0,
      Self::Windows => 3,
      Self::Winit => 12,
    }
  }

  fn table_symbol(self, symbol: &str) -> &str {
    if self == Self::Winit {
      return symbol.strip_prefix("KeyCode::").unwrap_or(symbol);
    }
    symbol
  }
}

impl fmt::Display for Backend {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::Enigo => "enigo",
      Self::Hut => "hut",
      Self::Windows => "windows",
      Self::Winit => "winit",
    })
  }
}

#[derive(Clone, Debug)]
pub struct Binding(pub Backend, pub Version);

impl fmt::Display for Binding {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}-{}", self.0, self.1)
  }
}

#[derive(Clone, Copy)]
enum Availability {
  Unavailable,
  Available(&'static str),
}

impl Availability {
  fn parse(backend: Backend, value: &str) -> Option<Self> {
    match value {
      "none" => Some(Self::Unavailable),
      "all" => Some(Self::Available("")),
      value if backend == Backend::Enigo => Some(Self::Available(match value {
        "windows" => "#[windows]",
        "linux" => "#[linux]",
        "macos" => "#[macos]",
        "windows|linux" => "#[windows|linux]",
        "windows|macos" => "#[windows|macos]",
        "linux|macos" => "#[linux|macos]",
        _ => return None,
      })),
      _ => None,
    }
  }
}

#[derive(Default)]
struct SymbolHistory<'a> {
  availability: BTreeMap<Version, Availability>,
  spelling: BTreeMap<Version, &'a str>,
}

fn before<'a, T>(history: &'a BTreeMap<Version, T>, version: &Version) -> Option<&'a T> {
  // The first boundary after this release supplies its historical value.
  history.range((Bound::Excluded(version), Bound::Unbounded)).next().map(|(_, value)| value)
}

fn is_literal(symbol: &str) -> bool {
  !matches!(symbol, "" | "-") && !symbol.ends_with('*') && !symbol.contains('!')
}

#[derive(Default)]
pub struct Changelog<'a> {
  changes: BTreeMap<Backend, BTreeMap<&'a str, SymbolHistory<'a>>>,
}

impl<'a> Changelog<'a> {
  pub fn read(csv: &'a str) -> Result<Self, String> {
    let mut lines = csv.lines();
    if lines.next() != Some("backend,symbol,version,field,before") {
      return Err("changelog.csv:1 expected backend,symbol,version,field,before".into());
    }
    let mut changelog = Self::default();
    for (index, line) in lines.enumerate() {
      let line = line.trim();
      if line.is_empty() {
        continue;
      }
      let error = |message: &str| format!("changelog.csv:{} {message}", index + 2);
      let [backend, symbol, version, field, before]: [&str; 5] =
        line.split(',').map(str::trim).collect::<Vec<_>>().try_into()
          .map_err(|_| error("expected five columns"))?;
      let backend = match backend {
        "enigo" => Backend::Enigo,
        "hut" => Backend::Hut,
        "windows" => Backend::Windows,
        "winit" => Backend::Winit,
        _ => return Err(error(&format!("unknown backend {backend:?}"))),
      };
      let symbol = backend.table_symbol(symbol);
      if !is_literal(symbol) {
        return Err(error("expected a literal symbol without a priority marker"));
      }
      let version = Version::parse(version).map_err(|e| error(&format!("invalid version: {e}")))?;
      let history = changelog.changes.entry(backend).or_default().entry(symbol).or_default();
      let duplicate = match field {
        "availability" => {
          let before = Availability::parse(backend, before)
            .ok_or_else(|| error(&format!("invalid availability {before:?} for {backend}")))?;
          history.availability.insert(version.clone(), before).is_some()
        }
        "symbol" => {
          let before = backend.table_symbol(before);
          if !is_literal(before) || before == symbol {
            return Err(error("expected a different literal for the older spelling"));
          }
          history.spelling.insert(version.clone(), before).is_some()
        }
        _ => return Err(error(&format!("unknown field {field:?}"))),
      };
      if duplicate {
        return Err(error(&format!("duplicate change for {backend} {symbol} {field} at {version}")));
      }
    }
    Ok(changelog)
  }

  pub fn project<'b>(
    &'b self,
    table: &Table<'b>,
    bindings: impl IntoIterator<Item = Binding>,
  ) -> Option<(Table<'b>, Vec<Binding>)> {
    let mut projected = None;
    let mut changed = Vec::new();
    for binding in bindings {
      let Binding(backend, version) = &binding;
      let Some(symbols) = self.changes.get(backend) else { continue };
      let column = backend.symbol_column();
      let mut affected = false;
      for (index, line) in table.lines.iter().enumerate() {
        let symbol = line.cells[column].text.trim_end_matches('*');
        let Some(history) = symbols.get(symbol) else { continue };
        let availability = before(&history.availability, version);
        let text = match availability {
          Some(Availability::Unavailable) => "",
          _ => before(&history.spelling, version).copied().unwrap_or(line.cells[column].text),
        };
        let enigo_gate = match (backend, availability) {
          (Backend::Enigo, Some(Availability::Available(gate))) => *gate,
          _ => line.cells[7].text,
        };
        if line.cells[column].text == text && line.cells[7].text == enigo_gate {
          continue;
        }
        let cells = &mut projected.get_or_insert_with(|| table.clone()).lines[index].cells;
        cells[column].text = text;
        if *backend == Backend::Enigo {
          cells[7].text = enigo_gate;
        }
        affected = true;
      }
      if affected {
        changed.push(binding);
      }
    }
    projected.map(|view| (view, changed))
  }
}
