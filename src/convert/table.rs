use std::collections::BTreeMap;

pub const COLUMN_COUNT: usize = 14;

// A literal names a code, optionally with a lower source priority (`*`).
// `-` inherits a single literal from the same key and is also secondary.
// Empty cells stay empty. A key fallback is a separate, one-hop lookup.
// Keys are qualified as `01_Mouse::MouseLeft` for sorting and lookup.

#[derive(Clone, Copy)]
pub struct Cell<'a> {
  pub text: &'a str,
  pub inherited: bool,
}

impl Cell<'_> {
  pub fn secondary(self) -> bool {
    self.inherited || self.text.ends_with('*')
  }
}

pub struct Line<'a> {
  pub key: &'a str,
  pub cells: [Cell<'a>; COLUMN_COUNT],
}

pub struct Table<'a> {
  pub lines: Vec<Line<'a>>,
  pub fallbacks: BTreeMap<&'a str, &'a str>,
}

fn key_group(key: &str) -> Option<(&str, &str)> {
  let (group, name) = key.split_once("::")?;
  let (order, group) = group.split_once('_')?;
  let is_name = |text: &str| {
    text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
      && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
  };
  (order.len() == 2 && order.bytes().all(|byte| byte.is_ascii_digit()) && is_name(group) && is_name(name))
    .then_some((order, group))
}

pub fn read(csv: &str) -> Result<Table<'_>, String> {
  let mut lines = Vec::new();
  let mut values = BTreeMap::new();
  let mut fallbacks = BTreeMap::new();
  let mut groups_by_order = BTreeMap::new();
  let mut order_by_group = BTreeMap::new();
  for (index, text) in csv.lines().enumerate() {
    let text = text.trim();
    if text.is_empty() || text.starts_with(';') {
      continue;
    }
    let fields = text.strip_suffix(',').unwrap_or(text).split(',').map(str::trim).collect::<Vec<_>>();
    let fields: [&str; COLUMN_COUNT + 2] = fields.try_into().map_err(|_: Vec<_>| {
      format!("convert.csv:{} has the wrong number of columns", index + 1)
    })?;
    let key = fields[0];
    let fallback = fields[COLUMN_COUNT + 1];
    let Some((order, group)) = key_group(key) else {
      return Err(format!("convert.csv:{} expected a key like 01_Mouse::MouseLeft, got {key:?}", index + 1));
    };
    if let Some(previous) = groups_by_order.insert(order, group) && previous != group {
      return Err(format!("convert.csv:{} assigns order {order} to both {previous} and {group}", index + 1));
    }
    if let Some(previous) = order_by_group.insert(group, order) && previous != order {
      return Err(format!("convert.csv:{} assigns orders {previous} and {order} to {group}", index + 1));
    }
    if !fallback.is_empty() && (fallback == key || fallbacks.insert(key, fallback).is_some()) {
      return Err(format!("convert.csv:{} has an invalid or repeated fallback for {key}", index + 1));
    }
    let group = values.entry(key).or_insert([None; COLUMN_COUNT]);
    let cells = std::array::from_fn(|column| {
      let text = fields[column + 1];
      if !matches!(text, "" | "-") {
        let literal = text.trim_end_matches('*');
        group[column] = match group[column] {
          None => Some(Ok(literal)),
          Some(Ok(previous)) if previous == literal => Some(Ok(literal)),
          _ => Some(Err(())),
        };
      }
      Cell { text, inherited: text == "-" }
    });
    lines.push((index + 1, Line { key, cells }));
  }
  for (key, fallback) in &fallbacks {
    if !values.contains_key(fallback) {
      return Err(format!("unknown fallback key {fallback:?} for {key}"));
    }
  }
  for (index, line) in &mut lines {
    for (column, cell) in line.cells.iter_mut().enumerate() {
      if cell.inherited {
        cell.text = match values[line.key][column] {
          Some(Ok(value)) if !["n!", "na!", "todo!", "none!"].iter().any(|prefix| value.starts_with(prefix)) => value,
          _ => return Err(format!(
            "convert.csv:{index} cannot inherit column {} for {} without one literal value",
            column + 2, line.key,
          )),
        };
      }
    }
  }
  Ok(Table { lines: lines.into_iter().map(|(_, line)| line).collect(), fallbacks })
}
