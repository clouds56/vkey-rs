// `version` is the first release with the new value, and `before` describes
// earlier releases. Availability is `none`, `all`, or an Enigo platform list.
use std::{collections::BTreeMap, fmt, ops::Bound};

use super::table::Table;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Backend {
  Enigo,
  Hut,
  Windows,
}

impl Backend {
  fn symbol_column(self) -> usize {
    match self {
      Self::Enigo => 6,
      Self::Hut => 0,
      Self::Windows => 3,
    }
  }
}

impl fmt::Display for Backend {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::Enigo => "enigo",
      Self::Hut => "hut",
      Self::Windows => "windows",
    })
  }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Version(pub u16, pub u16, pub u16);

impl Version {
  fn parse(value: &str) -> Option<Self> {
    let [major, minor, patch]: [&str; 3] = value.split('.').collect::<Vec<_>>().try_into().ok()?;
    Some(Self(major.parse().ok()?, minor.parse().ok()?, patch.parse().ok()?))
  }
}

impl fmt::Display for Version {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}.{}.{}", self.0, self.1, self.2)
  }
}

#[derive(Clone, Copy, Debug)]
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
pub struct Changelog<'a> {
  changes: BTreeMap<Backend, BTreeMap<&'a str, BTreeMap<Version, Availability>>>,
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
        _ => return Err(error(&format!("unknown backend {backend:?}"))),
      };
      if symbol.is_empty() || symbol == "-" || symbol.ends_with('*') {
        return Err(error("expected a literal symbol without a priority marker"));
      }
      let version = Version::parse(version).ok_or_else(|| error("expected a major.minor.patch version"))?;
      if field != "availability" {
        return Err(error(&format!("unknown field {field:?}")));
      }
      let before = Availability::parse(backend, before)
        .ok_or_else(|| error(&format!("invalid availability {before:?} for {backend}")))?;
      let versions = changelog.changes.entry(backend).or_default().entry(symbol).or_default();
      if versions.insert(version, before).is_some() {
        return Err(error(&format!("duplicate change for {backend} {symbol} at {version}")));
      }
    }
    Ok(changelog)
  }

  pub fn project<'b>(
    &self,
    table: &Table<'b>,
    bindings: impl IntoIterator<Item = Binding>,
  ) -> Option<(Table<'b>, Vec<Binding>)> {
    let mut projected = None;
    let mut changed = Vec::new();
    for binding @ Binding(backend, version) in bindings {
      let Some(symbols) = self.changes.get(&backend) else { continue };
      let column = backend.symbol_column();
      let mut affected = false;
      for (index, line) in table.lines.iter().enumerate() {
        let symbol = line.cells[column].text.trim_end_matches('*');
        let Some(versions) = symbols.get(symbol) else { continue };
        // The first boundary after this release supplies its historical value.
        let Some((_, before)) = versions.range((Bound::Excluded(version), Bound::Unbounded)).next() else {
          continue;
        };
        let (column, text) = match before {
          Availability::Unavailable => (column, ""),
          Availability::Available(attr) if backend == Backend::Enigo => (7, *attr),
          Availability::Available(_) => continue,
        };
        if line.cells[column].text == text {
          continue;
        }
        projected.get_or_insert_with(|| table.clone()).lines[index].cells[column].text = text;
        affected = true;
      }
      if affected {
        changed.push(binding);
      }
    }
    projected.map(|view| (view, changed))
  }
}
