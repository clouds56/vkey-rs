import argparse
import csv
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
from typing import TextIO


KEY_COLUMN = ";key"
SOURCE_CODES = {
  "hut::HUT": "hkcode",
  "winput::Vk": "vkcode",
  "windows::VIRTUAL_KEY": "vkcode",
  "enigo::Key": None,
  "xkeysym::Keysym": "keysym_code",
  "macos::KeyCode": "cgcode",
  "winit::KeyCode": None,
  "bevy_input::keyboard::KeyCode": None,
}
NUMERIC_COLUMNS = {column for column in SOURCE_CODES.values() if column} | {"make1code"}
PLACEHOLDERS = ("todo!", "na!", "n!", "none!")


@dataclass
class Row:
  line: int
  cells: dict[str, str]


def is_literal(value: str) -> bool:
  return value not in ("", "-") and not value.startswith(PLACEHOLDERS)


def parse_number(value: str) -> int:
  code = int(value[2:], 16) if value.startswith("0x") else int(value, 10)
  if not 0 <= code < 2**64:
    raise ValueError(value)
  return code


def check_table(source: TextIO) -> list[str]:
  reader = csv.reader(source, strict=True)
  header = [cell.strip() for cell in next(reader, [])]
  if header and not header[-1]:
    header.pop()
  if KEY_COLUMN not in header or len(set(header)) != len(header):
    return ["line 1: expected a unique ;key header and unique column names"]
  columns = [column for column in header if column not in (KEY_COLUMN, "fallback")]
  groups: dict[str, list[Row]] = defaultdict(list)
  errors: list[str] = []
  previous = None
  for cells in reader:
    cells = [cell.strip() for cell in cells]
    if not any(cells) or cells[0].startswith(";"):
      continue
    if len(cells) == len(header) + 1 and not cells[-1]:
      cells.pop()
    if len(cells) != len(header):
      errors.append(f"line {reader.line_num}: expected {len(header)} columns, found {len(cells)}")
      continue
    row = Row(reader.line_num, dict(zip(header, cells)))
    key = row.cells[KEY_COLUMN]
    if not key:
      errors.append(f"line {row.line}: missing key")
      continue
    if key != previous and key in groups:
      errors.append(f"line {row.line}: rows for {key} must be together")
    groups[key].append(row)
    previous = key

  primary_symbols = defaultdict(set)
  primary_codes = defaultdict(set)
  secondary = []
  known_codes = {}
  for key, rows in groups.items():
    fallback_rows = [row for row in rows if row.cells.get("fallback")]
    for row in fallback_rows:
      target = row.cells["fallback"]
      if target == key or target not in groups:
        errors.append(f"line {row.line}: {key} has invalid fallback {target!r}")
    for row in fallback_rows[1:]:
      errors.append(f"line {row.line}: {key} already has a fallback on line {fallback_rows[0].line}")

    inherited = {}
    numbers = {}
    numeric_columns_with_values = set()
    for column in columns:
      if column in NUMERIC_COLUMNS:
        if any(row.cells[column] for row in rows):
          numeric_columns_with_values.add(column)
        for row in rows:
          value = row.cells[column]
          if value:
            try:
              numbers[row.line, column] = parse_number(value)
            except ValueError:
              errors.append(f"line {row.line}: {key} {column} needs an explicit numeric value, got {value!r}")
          elif column in numeric_columns_with_values:
            errors.append(f"line {row.line}: {key} needs an explicit {column}")
        continue
      if column not in SOURCE_CODES:
        for row in rows:
          value = row.cells[column]
          if value == "-" or "*" in value:
            errors.append(f"line {row.line}: {key} {column} does not support '-' or '*'")
        continue
      literal_rows = [row for row in rows if is_literal(row.cells[column])]
      placeholder_rows = [row for row in rows if row.cells[column].startswith(PLACEHOLDERS)]
      values = {row.cells[column].removesuffix("*") for row in literal_rows}
      if literal_rows and placeholder_rows:
        for row in placeholder_rows:
          errors.append(
            f"line {row.line}: {key} {column} has {row.cells[column]} alongside a value on line {literal_rows[0].line}"
          )
      donor = None
      if len(values) == 1 and not placeholder_rows:
        inherited[column] = next(iter(values))
        donor = next((row for row in literal_rows if not row.cells[column].endswith("*")), literal_rows[0])
      for row in rows:
        value = row.cells[column]
        if donor is not None and row is not donor and value != "-":
          errors.append(f"line {row.line}: {key} {column} must use '-' for the value on line {donor.line}")
        elif not value:
          if len(values) > 1:
            errors.append(f"line {row.line}: {key} {column} has multiple values in the group and needs a literal on each row")
          else:
            errors.append(f"line {row.line}: {key} {column} is empty. Use an explicit marker such as todo!() or na!().")
        if value == "-" and column not in inherited:
          errors.append(f"line {row.line}: {key} {column} requires one literal value to use '-'")
        if "*" in value and (
          value.count("*") != 1 or not value.endswith("*") or not is_literal(value[:-1])
        ):
          errors.append(f"line {row.line}: {key} {column} has an invalid '*' marker in {value!r}")

    duplicates = {}
    group_primaries = {}
    group_secondary = []
    for row in rows:
      resolved = {
        column: row.cells[column] if column in NUMERIC_COLUMNS else (
          inherited.get(column, "-") if row.cells[column] == "-" else row.cells[column].removesuffix("*")
        )
        for column in columns
      }
      signature = tuple(numbers.get((row.line, column), value) for column, value in resolved.items())
      if signature in duplicates:
        errors.append(f"line {row.line}: duplicate row for {key}, first on line {duplicates[signature]}")
      else:
        duplicates[signature] = row.line

      for column, numeric_column in SOURCE_CODES.items():
        if column not in resolved or not is_literal(resolved[column]):
          continue
        literal = resolved[column]
        code = numbers.get((row.line, numeric_column)) if numeric_column else None
        if numeric_column in resolved and numeric_column not in numeric_columns_with_values:
          errors.append(f"line {row.line}: {key} {column} {literal} needs an explicit {numeric_column}")
        if code is not None:
          previous_code, previous_line = known_codes.setdefault((column, literal), (code, row.line))
          if previous_code != code:
            errors.append(f"line {row.line}: {column} {literal} has {code:#x}, conflicts with {previous_code:#x} on line {previous_line}")

        value = row.cells[column]
        if value == "-":
          continue
        if value.endswith("*"):
          group_secondary.append((row.line, key, column, literal, code))
          continue
        primary_symbols[column].add(literal)
        if code is not None:
          primary_codes[column].add(code)
        first_line = group_primaries.setdefault((column, literal), row.line)
        if code is not None:
          first_line = min(first_line, group_primaries.setdefault((column, code), row.line))
        if first_line != row.line and column not in inherited:
          errors.append(
            f"line {row.line}: {key} {column} repeats a primary code from line {first_line}. Use '*' when spellings differ."
          )

    if group_secondary and not group_primaries:
      errors.append(f"line {rows[0].line}: {key} has only starred keys. Give the group an unstarred key.")
    secondary.extend(group_secondary)

  for line, key, column, literal, code in secondary:
    if literal not in primary_symbols[column] and code not in primary_codes[column]:
      errors.append(f"line {line}: {key} {column} {literal}* has no unstarred code in its column")
  return errors


def require_valid_table(path: Path) -> None:
  try:
    with path.open(encoding="utf-8", newline="") as source:
      errors = check_table(source)
  except (OSError, csv.Error) as error:
    raise SystemExit(f"{path}: {error}") from error
  if errors:
    raise SystemExit("\n".join(f"{path}:{error}" for error in errors))


if __name__ == "__main__":
  parser = argparse.ArgumentParser(description="Check key groups in convert.csv")
  parser.add_argument("table", nargs="?", type=Path, default=Path(__file__).resolve().parent.parent / "src/convert/convert.csv")
  require_valid_table(parser.parse_args().table)
